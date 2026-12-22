//! Resolution. One queue holds everything that still has to happen, so order
//! is explicit: a card's own effects first, then triggers in the order they
//! went off. Deaths are settled together after each entry finishes.
use super::{cards::*, *};
use anyhow::{Result, ensure};
use rand::Rng;

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Opening {
        seat: u8,
        replaced: u8,
    },
    Turn {
        seat: u8,
        turn: u16,
    },
    Play {
        seat: u8,
        /// Missing for a secret the reader may not see.
        card: Option<CardId>,
        target: Option<Who>,
    },
    Power {
        seat: u8,
        card: CardId,
        target: Option<Who>,
    },
    Attack {
        from: Who,
        to: Who,
    },
    Trigger {
        unit: Who,
    },
    Summon {
        seat: u8,
        unit: Who,
        card: CardId,
        slot: u8,
    },
    /// Changed into something else. The new unit is summoned in its place.
    Transform {
        unit: Who,
    },
    /// Changes sides.
    Steal {
        seat: u8,
        unit: Who,
    },
    Equip {
        seat: u8,
        card: CardId,
    },
    Sharpen {
        seat: u8,
        attack: i16,
        durability: i16,
    },
    Break {
        seat: u8,
        card: CardId,
    },
    /// A secret is laid, or shows itself.
    Hide {
        seat: u8,
    },
    Reveal {
        seat: u8,
        card: CardId,
    },
    Discard {
        seat: u8,
        card: CardId,
    },
    Damage {
        to: Who,
        n: i16,
    },
    Heal {
        to: Who,
        n: i16,
    },
    Armor {
        seat: u8,
        n: i16,
    },
    Shell {
        unit: Who,
    },
    Buff {
        unit: Who,
        attack: i16,
        health: i16,
    },
    Freeze {
        unit: Who,
    },
    Silence {
        unit: Who,
    },
    Return {
        unit: Who,
    },
    Death {
        unit: Who,
        card: CardId,
    },
    /// The card is present only if the reader may know it.
    Draw {
        seat: u8,
        card: Option<CardId>,
    },
    Gain {
        seat: u8,
        card: Option<CardId>,
        /// Chosen in private.
        secret: bool,
    },
    /// Drawn or gained with a full hand, and lost.
    Burn {
        seat: u8,
        card: CardId,
    },
    Fatigue {
        seat: u8,
        n: i16,
    },
    Offer {
        seat: u8,
    },
    Over {
        outcome: Outcome,
    },
}

pub trait Log {
    fn emit(&mut self, event: Event);
}
/// Search discards events.
impl Log for () {
    fn emit(&mut self, _: Event) {}
}
impl Log for Vec<Event> {
    fn emit(&mut self, event: Event) {
        self.push(event);
    }
}

struct Resolver<'a, L> {
    g: &'a mut Duel,
    log: &'a mut L,
}

static STRIKE: [Effect; 1] = [Effect::Strike];
static SPRING_ATTACK: [Effect; 1] = [Effect::Spring(Snag::Attack)];
static SPRING_PLAY: [Effect; 1] = [Effect::Spring(Snag::Play)];
static SPRING_FALLEN: [Effect; 1] = [Effect::Spring(Snag::Fallen)];

impl Duel {
    /// Reject anything not in `actions`, then resolve it.
    pub fn play(&mut self, action: Action, log: &mut impl Log) -> Result<()> {
        let mut legal = vec![];
        self.actions(&mut legal);
        ensure!(legal.contains(&action), "{action:?} is not legal here");
        self.apply(action, log);
        Ok(())
    }

    /// Resolve an action already known to be legal.
    pub fn apply(&mut self, action: Action, log: &mut impl Log) {
        Resolver { g: self, log }.act(action);
    }
}

impl<L: Log> Resolver<'_, L> {
    fn act(&mut self, action: Action) {
        let seat = self.g.side;
        let lib = self.g.lib;
        match action {
            Action::Keep(mask) => return self.open(seat, mask),
            Action::Pick(i) => self.pick(seat, usize::from(i)),
            Action::Play(i, target, slot) => self.play(seat, usize::from(i), target, slot),
            Action::Power(target) => {
                let me = self.g.player_mut(seat);
                let card = me.power;
                me.powered = true;
                me.mana -= lib[card].cost;
                self.log.emit(Event::Power { seat, card, target });
                self.queue(Task {
                    effects: &lib[card].play,
                    seat,
                    picked: target,
                    ..Task::default()
                });
            }
            Action::Attack(from, to) => self.attack(seat, from, to),
            Action::End => {
                self.fire(When::TurnEnd, seat, 0);
                self.g.ending = true;
            }
        }
        self.run();
    }

    fn play(&mut self, seat: u8, i: usize, target: Option<Who>, slot: u8) {
        let lib = self.g.lib;
        let held = self.g.player(seat).hand[i];
        let cost = self.g.price(seat, &held);
        let (def, card) = (held.def, &lib[held.def]);
        let me = self.g.player_mut(seat);
        me.hand.remove(i);
        me.mana -= cost;
        me.played = me.played.saturating_add(1);
        me.owed += card.overload;
        if me
            .promise
            .is_some_and(|p| p.kind == card.kind && (!p.trap || card.trap.is_some()))
        {
            me.promise = None;
        }
        self.log.emit(Event::Play {
            seat,
            card: Some(def),
            target,
        });
        self.fire(When::Play, seat, 0);
        if card.overload > 0 {
            self.fire(When::Overload, seat, 0);
        }
        let mut task = Task {
            effects: &card.play,
            seat,
            picked: target,
            ..Task::default()
        };
        match card.kind {
            Kind::Unit => {
                let uid = self.summon(seat, def, usize::from(slot));
                self.fire(When::Summoning, seat, uid);
                self.queue(Task { this: uid, ..task });
                self.fire(When::Summon, seat, uid);
                self.queue_spring(&SPRING_PLAY, seat, uid, None, def);
            }
            Kind::Weapon => {
                self.equip(seat, def);
                self.queue(task);
            }
            _ => {
                let me = self.g.player_mut(seat);
                me.spells = me.spells.saturating_add(1);
                if card.trap.is_some() {
                    me.secrets.push(held);
                    self.log.emit(Event::Hide { seat });
                    self.fire(When::Hide, seat, 0);
                } else if self.countered(seat) {
                    return;
                }
                self.fire(When::Casting, seat, 0);
                task.spell = true;
                self.queue(task);
                self.fire(When::Cast, seat, 0);
            }
        }
    }

    // An empty effect list never needs a queue entry.
    fn queue(&mut self, task: Task) {
        if !task.effects.is_empty() {
            // A full queue drops the newest trigger. No printed combination
            // comes close, and a bound keeps every action finite.
            self.g.tasks.push(Task {
                times: task.times.max(1),
                ..task
            });
        }
    }

    // Only bother when the other side has something waiting.
    fn queue_spring(
        &mut self,
        effects: &'static [Effect],
        seat: u8,
        this: u16,
        picked: Option<Who>,
        card: CardId,
    ) {
        if !self.g.player(1 - seat).secrets.is_empty() {
            self.queue(Task {
                effects,
                seat,
                this,
                picked,
                card,
                ..Task::default()
            });
        }
    }

    fn run(&mut self) {
        for _ in 0..1024 {
            self.settle();
            if self.g.phase != Phase::Main {
                return;
            }
            let Some(task) = self.g.tasks.first().copied() else {
                if !self.g.ending {
                    return;
                }
                self.pass();
                continue;
            };
            self.step(task);
            if self.g.phase == Phase::Choice {
                return;
            }
        }
        // Unreachable with sensible cards. Stop a runaway loop of triggers.
        self.g.tasks.clear();
    }

    // Run the first queue entry until it finishes or starts something nested.
    fn step(&mut self, task: Task) {
        for (i, effect) in task.effects.iter().enumerate().skip(usize::from(task.next)) {
            self.g.tasks[0].next = i as u8 + 1;
            if self.effect(effect, task) {
                return;
            }
        }
        let head = &mut self.g.tasks[0];
        if head.times > 1 {
            head.times -= 1;
            head.next = 0;
        } else {
            self.g.tasks.remove(0);
        }
    }

    // True when nested effects or a choice must run before the next effect.
    fn effect(&mut self, effect: &'static Effect, t: Task) -> bool {
        let seat = t.seat;
        let lib = self.g.lib;
        let n = |g: &Duel, n: Amount| g.amount(n, t.view());
        match effect {
            Effect::Damage { n: amount, to } => {
                let (keys, extra) = self.force(t);
                let fixed = n(self.g, *amount);
                for who in self.targets(*to, t).iter() {
                    let n = match *amount {
                        Amount::Between { low, high } => self.g.dice.random_range(low..=high),
                        _ => fixed,
                    };
                    self.damage(seat, keys, *who, n + extra);
                }
            }
            Effect::Split { n: amount, among } => {
                let (keys, extra) = self.force(t);
                for _ in 0..n(self.g, *amount) + extra {
                    // Later points skip anyone the earlier ones have finished.
                    if let Some(&who) = self.targets(Target::Random(*among), t).first() {
                        self.damage(seat, keys, who, 1);
                    }
                }
            }
            Effect::Heal { n: amount, to } => {
                let n = n(self.g, *amount);
                for who in self.targets(*to, t).iter() {
                    self.heal(*who, n);
                }
            }
            Effect::Armor(amount) => self.armor(seat, n(self.g, *amount)),
            Effect::Buff {
                attack,
                health,
                keys,
                fleeting,
                to,
            } => {
                let (attack, health) = (n(self.g, *attack), n(self.g, *health));
                for who in self.targets(*to, t).iter() {
                    match *who {
                        Who::Hero(s) => {
                            let p = self.g.player_mut(s);
                            p.fleeting += attack;
                            p.immune |= keys.contains(Keys::IMMUNE);
                        }
                        Who::Unit(uid) => {
                            let Some(u) = self.g.unit_mut(uid) else {
                                continue;
                            };
                            if *fleeting {
                                u.fleeting += attack;
                                u.brief |= *keys;
                            } else {
                                u.attack += attack;
                                u.keys |= *keys;
                            }
                            u.health += health;
                            u.max += health;
                        }
                    }
                    self.log.emit(Event::Buff {
                        unit: *who,
                        attack,
                        health,
                    });
                }
            }
            Effect::Set { attack, health, to } => {
                for who in self.targets(*to, t).iter() {
                    let uid = match *who {
                        Who::Unit(uid) => uid,
                        Who::Hero(s) => {
                            if let Some(n) = health {
                                self.g.player_mut(s).health = self.g.amount(*n, t.view());
                            }
                            continue;
                        }
                    };
                    let ctx = Ctx {
                        picked: Some(*who),
                        ..t.view()
                    };
                    let attack = attack.map(|n| self.g.amount(n, ctx));
                    let health = health.map(|n| self.g.amount(n, ctx));
                    let Some(u) = self.g.unit_mut(uid) else {
                        continue;
                    };
                    let before = (u.attack, u.health);
                    if let Some(n) = attack {
                        (u.attack, u.fleeting) = (n, 0);
                    }
                    if let Some(n) = health {
                        u.max = n + u.lent.health;
                        u.health = u.max;
                    }
                    let (attack, health) = (u.attack - before.0, u.health - before.1);
                    self.log.emit(Event::Buff {
                        unit: *who,
                        attack,
                        health,
                    });
                }
            }
            Effect::Swap(to) => {
                for who in self.targets(*to, t).iter() {
                    if let Who::Unit(uid) = *who
                        && let Some(u) = self.g.unit_mut(uid)
                    {
                        let attack = (u.attack + u.fleeting).max(0);
                        let change = u.health - attack;
                        (u.attack, u.fleeting) = (u.health, 0);
                        (u.max, u.health) = (attack, attack);
                        self.log.emit(Event::Buff {
                            unit: *who,
                            attack: change,
                            health: -change,
                        });
                    }
                }
            }
            Effect::Strip { keys, to } => {
                for who in self.targets(*to, t).iter() {
                    if let Who::Unit(uid) = *who
                        && let Some(u) = self.g.unit_mut(uid)
                    {
                        u.keys.remove(*keys);
                        u.brief.remove(*keys);
                    }
                }
            }
            Effect::Destroy(to) => {
                for who in self.targets(*to, t).iter() {
                    if let Who::Unit(uid) = *who
                        && let Some(u) = self.g.unit_mut(uid)
                    {
                        u.doomed = true;
                    }
                }
            }
            Effect::Freeze(to) => {
                for who in self.targets(*to, t).iter() {
                    self.freeze(*who);
                }
            }
            Effect::Silence(to) => {
                for who in self.targets(*to, t).iter() {
                    if let Who::Unit(uid) = *who
                        && let Some(u) = self.g.unit_mut(uid)
                    {
                        let def = &lib[u.def];
                        u.silent = true;
                        u.frozen = false;
                        (u.keys, u.brief) = (Keys::empty(), Keys::empty());
                        u.charms.clear();
                        (u.attack, u.fleeting) = (def.attack, 0);
                        u.max = def.health + u.lent.health;
                        u.health = u.health.min(u.max);
                        self.log.emit(Event::Silence { unit: *who });
                    }
                }
            }
            Effect::Return { to, less } => {
                for who in self.targets(*to, t).iter() {
                    if let Some((owner, slot)) = self.place(*who) {
                        let unit = self.g.player_mut(owner).board.remove(slot);
                        self.log.emit(Event::Return { unit: *who });
                        let mut card = Card::new(unit.def, Origin::Known);
                        card.less = *less;
                        self.receive(owner, card);
                    }
                }
            }
            Effect::Steal { to, fleeting } => {
                for who in self.targets(*to, t).iter() {
                    if let Some((owner, slot)) = self.place(*who)
                        && owner != seat
                    {
                        self.steal(owner, slot, *fleeting);
                    }
                }
            }
            Effect::Transform { to, card } => {
                for who in self.targets(*to, t).iter() {
                    if let Some((owner, slot)) = self.place(*who) {
                        let new = Unit::new(0, &lib[card.id], card.id);
                        self.replace(owner, slot, new);
                    }
                }
            }
            Effect::Mimic(to) => {
                if let Some(&who) = self.targets(*to, t).first()
                    && let Some((from, i)) = self.place(who)
                    && let Some((owner, slot)) = self.g.find(t.this)
                {
                    let model = self.g.player(from).board[i];
                    self.replace(owner, slot, model);
                }
            }
            Effect::Revive { health } => {
                let uid = self.enter(seat, t.card);
                if let (Some(n), Some(u)) = (health, self.g.unit_mut(uid)) {
                    u.health = *n;
                }
            }
            Effect::Attach { to, card } => {
                for who in self.targets(*to, t).iter() {
                    if let Who::Unit(uid) = *who
                        && let Some(u) = self.g.unit_mut(uid)
                    {
                        u.charms.push(card.id);
                        self.log.emit(Event::Buff {
                            unit: *who,
                            attack: 0,
                            health: 0,
                        });
                    }
                }
            }
            Effect::Draw(amount) => {
                for _ in 0..n(self.g, *amount) {
                    self.draw(seat);
                }
            }
            Effect::Dig(n) => {
                let mut offer: List<CardId, 3> = List::default();
                for _ in 0..*n {
                    if let Some(id) = self.g.player_mut(seat).deck.pop() {
                        offer.push(id);
                    }
                }
                if offer.is_empty() {
                    return false;
                }
                self.g.offer = Offer::Deck(offer);
                self.g.phase = Phase::Choice;
                self.log.emit(Event::Offer { seat });
                return true;
            }
            Effect::Fetch {
                what,
                n: amount,
                less,
            } => {
                for _ in 0..n(self.g, *amount) {
                    let me = self.g.player_mut(seat);
                    // The deck is in random order, so the topmost will do.
                    if let Some(i) = me.deck.iter().rposition(|&id| what.admits(&lib[id])) {
                        let def = me.deck.remove(i);
                        let mut card = Card::new(def, Origin::Deck);
                        card.less = *less;
                        self.receive(seat, card);
                    }
                }
            }
            Effect::Discard(amount) => {
                for _ in 0..n(self.g, *amount) {
                    let held = self.g.player(seat).hand.len();
                    if held > 0 {
                        let i = self.g.dice.random_range(0..held);
                        let card = self.g.player_mut(seat).hand.remove(i).def;
                        self.log.emit(Event::Discard { seat, card });
                    }
                }
            }
            Effect::Copy { of, hand } => {
                for who in self.targets(*of, t).iter() {
                    let Some((owner, slot)) = self.place(*who) else {
                        continue;
                    };
                    let model = self.g.player(owner).board[slot];
                    if *hand {
                        self.receive(seat, Card::new(model.def, Origin::Known));
                    } else {
                        let end = self.g.player(seat).board.len();
                        let uid = self.settle_in(seat, model, end);
                        self.fire(When::Summoning, seat, uid);
                        self.fire(When::Summon, seat, uid);
                    }
                }
            }
            Effect::Conjure {
                what,
                n: amount,
                hand,
            } => {
                for _ in 0..n(self.g, *amount) {
                    let Some(id) = self.find_card(what, seat, &[]) else {
                        break;
                    };
                    if *hand || lib[id].kind != Kind::Unit {
                        self.receive(seat, Card::new(id, Origin::Found(what.index)));
                    } else {
                        self.enter(seat, id);
                    }
                }
            }
            Effect::Spy { deck, n: amount } => {
                for _ in 0..n(self.g, *amount) {
                    let foe = self.g.player(1 - seat);
                    let len = if *deck {
                        foe.deck.len()
                    } else {
                        foe.hand.len()
                    };
                    if len == 0 {
                        break;
                    }
                    let i = self.g.dice.random_range(0..len);
                    let foe = self.g.player(1 - seat);
                    let def = if *deck { foe.deck[i] } else { foe.hand[i].def };
                    self.receive(seat, Card::new(def, Origin::Copied));
                }
            }
            Effect::Equip(card) => self.equip(seat, card.id),
            Effect::Sharpen { attack, durability } => {
                let (attack, durability) = (n(self.g, *attack), n(self.g, *durability));
                let me = self.g.player_mut(seat);
                if me.armed() {
                    me.weapon.attack += attack;
                    me.weapon.durability += durability;
                    self.log.emit(Event::Sharpen {
                        seat,
                        attack,
                        durability,
                    });
                }
            }
            Effect::Disarm => self.break_weapon(seat),
            Effect::Expose => self.g.player_mut(seat).secrets.clear(),
            Effect::Promise { less, kind, trap } => {
                self.g.player_mut(seat).promise = Some(Promise {
                    kind: *kind,
                    trap: *trap,
                    less: *less,
                });
            }
            Effect::Inherit(card) => {
                let me = self.g.player_mut(seat);
                (me.power, me.powered) = (card.id, false);
            }
            Effect::Rally(cards) => {
                let missing = |c: &&Named| {
                    let board = &self.g.player(seat).board;
                    board.iter().all(|u| u.def != c.id)
                };
                let open: Vec<_> = cards.iter().filter(missing).map(|c| c.id).collect();
                if !open.is_empty() {
                    let i = self.g.dice.random_range(0..open.len());
                    self.enter(seat, open[i]);
                }
            }
            Effect::Lottery(effects) => {
                let i = self.g.dice.random_range(0..effects.len());
                return self.nest(&effects[i..=i], 1, t);
            }
            Effect::Rival(effects) => {
                return self.nest(
                    effects,
                    1,
                    Task {
                        seat: 1 - seat,
                        ..t
                    },
                );
            }
            Effect::Redirect(to) => {
                if let Some(&who) = self.targets(*to, t).first()
                    && let Some(strike) = self
                        .g
                        .tasks
                        .iter_mut()
                        .find(|t| matches!(t.effects, [Effect::Strike]))
                {
                    strike.picked = Some(who);
                }
            }
            Effect::Summon { card, n: amount } => {
                for _ in 0..n(self.g, *amount) {
                    self.enter(seat, card.id);
                }
            }
            Effect::Gain { card, n: amount } => {
                for _ in 0..n(self.g, *amount) {
                    self.receive(seat, Card::new(card.id, Origin::Known));
                }
            }
            Effect::Discover(pool) => {
                let mut offer: List<CardId, 3> = List::default();
                while !offer.full()
                    && let Some(id) = self.find_card(pool, seat, &offer)
                {
                    offer.push(id);
                }
                if offer.is_empty() {
                    return false;
                }
                self.g.offer = Offer::Cards(offer, pool.index);
                self.g.phase = Phase::Choice;
                self.log.emit(Event::Offer { seat });
                return true;
            }
            Effect::Choose(modes) => {
                self.g.offer = Offer::Modes(modes, t);
                self.g.phase = Phase::Choice;
                self.log.emit(Event::Offer { seat });
                return true;
            }
            Effect::Mana(n) => {
                let me = self.g.player_mut(seat);
                me.mana = (me.mana + n).min(CRYSTALS);
            }
            Effect::Crystal(n) => {
                let me = self.g.player_mut(seat);
                me.crystals = me.crystals.saturating_add_signed(*n).min(CRYSTALS);
                me.mana = me.mana.min(me.crystals.max(1));
            }
            Effect::Repeat { times, effects } => {
                let times = n(self.g, *times).clamp(0, 99) as u8;
                return times > 0 && self.nest(effects, times, t);
            }
            Effect::If {
                have,
                at_least,
                then,
                otherwise,
            } => {
                let have = match *have {
                    Amount::Between { low, high } => self.g.dice.random_range(low..=high),
                    have => n(self.g, have),
                };
                let met = have >= *at_least;
                return self.nest(if met { then } else { otherwise }, 1, t);
            }
            Effect::Strike => self.strike(seat, t.this, t.picked),
            Effect::Spring(snag) => return self.spring(*snag, t),
        }
        false
    }

    fn nest(&mut self, effects: &'static [Effect], times: u8, parent: Task) -> bool {
        !effects.is_empty()
            && self.g.tasks.insert(
                0,
                Task {
                    effects,
                    times,
                    next: 0,
                    ..parent
                },
            )
    }

    // What the source of an effect adds to its damage.
    fn force(&self, t: Task) -> (Keys, i16) {
        if t.spell {
            (Keys::empty(), self.g.player(t.seat).focus)
        } else {
            let source = self.g.unit(t.this);
            (source.map_or(Keys::empty(), Unit::abilities), 0)
        }
    }

    fn place(&self, who: Who) -> Option<(u8, usize)> {
        match who {
            Who::Unit(uid) => self.g.find(uid),
            Who::Hero(_) => None,
        }
    }

    fn neighbors(&self, uid: u16, out: &mut List<Who, 16>) {
        if let Some((seat, slot)) = self.g.find(uid) {
            let board = &self.g.player(seat).board;
            for i in [slot.wrapping_sub(1), slot + 1] {
                if let Some(u) = board.get(i) {
                    out.push(Who::Unit(u.uid));
                }
            }
        }
    }

    fn targets(&mut self, to: Target, t: Task) -> List<Who, 16> {
        let mut out = List::default();
        let unit = |uid: u16| (uid != 0).then_some(Who::Unit(uid));
        let single = match to {
            Target::Picked => t.picked,
            Target::This => unit(t.this),
            Target::It => unit(t.it),
            Target::Newest => unit(self.g.newest),
            Target::Hero => Some(Who::Hero(t.seat)),
            Target::EnemyHero => Some(Who::Hero(1 - t.seat)),
            Target::Neighbors => {
                self.neighbors(t.this, &mut out);
                None
            }
            Target::Beside => {
                if let Some(Who::Unit(uid)) = t.picked {
                    self.neighbors(uid, &mut out);
                }
                None
            }
            Target::All(f) | Target::Random(f) | Target::Few(_, f) | Target::Spare(f) => {
                for who in self.g.everyone(t.seat) {
                    if self.g.fits(f, t.view(), who) {
                        out.push(who);
                    }
                }
                let keep = match to {
                    Target::Random(_) => 1,
                    Target::Few(n, _) => usize::from(n),
                    Target::Spare(_) => out.len().saturating_sub(1),
                    _ => out.len(),
                };
                while out.len() > keep {
                    let i = self.g.dice.random_range(0..out.len());
                    out.remove(i);
                }
                None
            }
        };
        // A chosen target may have left play while earlier effects resolved.
        if let Some(who) = single
            && match who {
                Who::Hero(_) => true,
                Who::Unit(uid) => self.g.unit(uid).is_some_and(Unit::alive),
            }
        {
            out.push(who);
        }
        out
    }

    fn find_card(&mut self, pool: &Pool, seat: u8, taken: &[CardId]) -> Option<CardId> {
        let mut dice = self.g.dice;
        let found = self.g.candidate(pool.index, seat, taken, &mut dice);
        self.g.dice = dice;
        found
    }

    fn fire(&mut self, when: When, seat: u8, subject: u16) {
        let lib = self.g.lib;
        let tribe = self.g.unit(subject).map(|u| lib[u.def].tribe);
        self.fire_for(when, seat, subject, tribe.unwrap_or_default());
    }

    // Tell everything in play that something happened on one side.
    fn fire_for(&mut self, when: When, seat: u8, subject: u16, tribe: Tribes) {
        let lib = self.g.lib;
        // A unit does not react to its own arrival.
        let aloof = matches!(when, When::Summoning | When::Summon);
        for s in [seat, 1 - seat] {
            let p = self.g.player(s);
            if p.armed() {
                let weapon = p.weapon.def;
                self.heed(when, seat, subject, tribe, (s, 0), weapon);
            }
            for i in 0..self.g.player(s).board.len() {
                let u = self.g.player(s).board[i];
                // Whoever is dying of a wound still feels it.
                let gone = !u.alive() && when != When::Wound;
                if gone || (aloof && u.uid == subject) {
                    continue;
                }
                for id in u.texts() {
                    if !lib[id].on.is_empty() {
                        self.heed(when, seat, subject, tribe, (s, u.uid), id);
                    }
                }
            }
        }
    }

    // Queue the triggers of one card that care about this.
    fn heed(
        &mut self,
        when: When,
        seat: u8,
        subject: u16,
        tribe: Tribes,
        (owner, uid): (u8, u16),
        id: CardId,
    ) {
        let ctx = Ctx {
            seat: owner,
            this: uid,
            picked: None,
        };
        for trigger in &self.g.lib[id].on {
            if trigger.when == when
                && trigger.side.covers(owner == seat)
                && (trigger.tribe.is_empty() || trigger.tribe.intersects(tribe))
                && trigger
                    .of
                    .is_none_or(|f| subject != 0 && self.g.fits(f, ctx, Who::Unit(subject)))
            {
                let unit = if uid == 0 {
                    Who::Hero(owner)
                } else {
                    Who::Unit(uid)
                };
                self.log.emit(Event::Trigger { unit });
                self.queue(Task {
                    effects: &trigger.effects,
                    seat: owner,
                    this: uid,
                    it: subject,
                    ..Task::default()
                });
            }
        }
    }

    // Triggers about the unit itself rather than its neighbors.
    fn fire_own(&mut self, when: When, seat: u8, uid: u16) {
        let Some(&u) = self.g.unit(uid).filter(|u| u.alive()) else {
            return;
        };
        for id in u.texts() {
            self.heed(when, seat, 0, Tribes::empty(), (seat, uid), id);
        }
    }

    fn damage(&mut self, seat: u8, keys: Keys, to: Who, n: i16) {
        if n <= 0 {
            return;
        }
        match to {
            Who::Hero(s) => {
                let fatal = {
                    let p = self.g.player(s);
                    if p.immune {
                        return;
                    }
                    n >= p.health + p.armor
                };
                if fatal && s != self.g.side && self.saved(s) {
                    return;
                }
                let p = self.g.player_mut(s);
                let blocked = n.min(p.armor);
                p.armor -= blocked;
                p.health -= n - blocked;
                self.log.emit(Event::Damage { to, n });
            }
            Who::Unit(uid) => {
                let Some((owner, slot)) = self.g.find(uid) else {
                    return;
                };
                let u = &mut self.g.player_mut(owner).board[slot];
                if u.has(Keys::IMMUNE) {
                    return;
                }
                if u.has(Keys::SHELL) {
                    u.keys.remove(Keys::SHELL);
                    return self.log.emit(Event::Shell { unit: to });
                }
                u.health -= n;
                u.doomed |= keys.contains(Keys::VENOM);
                self.log.emit(Event::Damage { to, n });
                self.fire_own(When::Hurt, owner, uid);
                self.fire(When::Wound, owner, uid);
            }
        }
        if keys.contains(Keys::CHILL) {
            self.freeze(to);
        }
        if keys.contains(Keys::DRAIN) {
            self.heal(Who::Hero(seat), n);
        }
    }

    fn freeze(&mut self, who: Who) {
        match who {
            Who::Hero(s) => self.g.player_mut(s).frozen = true,
            Who::Unit(uid) => match self.g.unit_mut(uid) {
                Some(u) => u.frozen = true,
                None => return,
            },
        }
        self.log.emit(Event::Freeze { unit: who });
    }

    fn heal(&mut self, to: Who, n: i16) {
        let (seat, uid) = match to {
            Who::Hero(s) => (s, 0),
            Who::Unit(uid) => match self.g.find(uid) {
                Some((s, _)) => (s, uid),
                None => return,
            },
        };
        let (health, max) = match self.g.unit_mut(uid) {
            Some(u) => {
                let max = u.max;
                (&mut u.health, max)
            }
            None => (&mut self.g.player_mut(seat).health, HEALTH),
        };
        let n = n.min(max - *health);
        if n > 0 {
            *health += n;
            self.log.emit(Event::Heal { to, n });
            self.fire(When::Mend, seat, uid);
        }
    }

    fn armor(&mut self, seat: u8, n: i16) {
        self.g.player_mut(seat).armor += n;
        self.log.emit(Event::Armor { seat, n });
    }

    fn equip(&mut self, seat: u8, def: CardId) {
        self.break_weapon(seat);
        let card = &self.g.lib[def];
        self.g.player_mut(seat).weapon = Weapon {
            def,
            attack: card.attack,
            durability: card.health,
        };
        self.log.emit(Event::Equip { seat, card: def });
    }

    fn break_weapon(&mut self, seat: u8) {
        let lib = self.g.lib;
        let me = self.g.player_mut(seat);
        if me.weapon == Weapon::default() {
            return;
        }
        let card = std::mem::take(&mut me.weapon).def;
        self.log.emit(Event::Break { seat, card });
        self.queue(Task {
            effects: &lib[card].death,
            seat,
            ..Task::default()
        });
    }

    /// Summon a printed unit at the end of the line. Zero if there is no room.
    fn enter(&mut self, seat: u8, def: CardId) -> u16 {
        let uid = self.summon(seat, def, self.g.player(seat).board.len());
        self.fire(When::Summoning, seat, uid);
        self.fire(When::Summon, seat, uid);
        uid
    }

    fn summon(&mut self, seat: u8, def: CardId, slot: usize) -> u16 {
        let unit = Unit::new(0, &self.g.lib[def], def);
        self.settle_in(seat, unit, slot)
    }

    // Give a unit a name and a place, and nothing else.
    fn settle_in(&mut self, seat: u8, model: Unit, slot: usize) -> u16 {
        self.g.newest = 0;
        if self.g.player(seat).board.full() {
            return 0;
        }
        self.g.next += 1;
        let uid = self.g.next;
        self.g.newest = uid;
        // A copy has to earn its auras again.
        let own = model.max - model.lent.health;
        self.g.player_mut(seat).board.insert(
            slot,
            Unit {
                uid,
                fresh: true,
                swings: 0,
                loan: false,
                lent: Lent::default(),
                max: own,
                health: model.health.min(own),
                ..model
            },
        );
        self.log.emit(Event::Summon {
            seat,
            unit: Who::Unit(uid),
            card: model.def,
            slot: slot as u8,
        });
        self.g.refresh();
        uid
    }

    fn replace(&mut self, owner: u8, slot: usize, model: Unit) {
        let old = self.g.player_mut(owner).board.remove(slot);
        self.log.emit(Event::Transform {
            unit: Who::Unit(old.uid),
        });
        self.settle_in(owner, model, slot);
    }

    fn steal(&mut self, owner: u8, slot: usize, fleeting: bool) {
        let thief = 1 - owner;
        if self.g.player(thief).board.full() {
            self.g.player_mut(owner).board[slot].doomed = true;
            return;
        }
        let mut unit = self.g.player_mut(owner).board.remove(slot);
        (unit.fresh, unit.swings, unit.loan) = (true, 0, fleeting);
        self.g.player_mut(thief).board.push(unit);
        self.log.emit(Event::Steal {
            seat: thief,
            unit: Who::Unit(unit.uid),
        });
        self.g.refresh();
    }

    fn receive(&mut self, seat: u8, card: Card) {
        let (def, origin) = (card.def, card.origin);
        let event = if self.g.player_mut(seat).hand.push(card) {
            let card = Some(def);
            if origin == Origin::Deck {
                Event::Draw { seat, card }
            } else {
                let secret = origin != Origin::Known;
                Event::Gain { seat, card, secret }
            }
        } else {
            Event::Burn { seat, card: def }
        };
        self.log.emit(event);
    }

    fn draw(&mut self, seat: u8) {
        let me = self.g.player_mut(seat);
        if let Some(def) = me.deck.pop() {
            return self.receive(seat, Card::new(def, Origin::Deck));
        }
        me.fatigue += 1;
        let n = me.fatigue;
        self.log.emit(Event::Fatigue { seat, n });
        self.damage(seat, Keys::empty(), Who::Hero(seat), n);
    }

    // Declare the attack, let everything react, and only then trade blows.
    fn attack(&mut self, seat: u8, from: Who, to: Who) {
        self.log.emit(Event::Attack { from, to });
        let uid = match from {
            Who::Hero(_) => {
                self.g.player_mut(seat).swings += 1;
                self.fire(When::HeroAttack, seat, 0);
                0
            }
            Who::Unit(uid) => {
                let unit = self.g.unit_mut(uid).expect("a legal attacker is in play");
                unit.swings += 1;
                unit.keys.remove(Keys::STEALTH);
                unit.brief.remove(Keys::STEALTH);
                uid
            }
        };
        self.queue_spring(&SPRING_ATTACK, seat, uid, Some(to), CardId::default());
        self.queue(Task {
            effects: &STRIKE,
            seat,
            this: uid,
            picked: Some(to),
            ..Task::default()
        });
    }

    fn strike(&mut self, seat: u8, uid: u16, to: Option<Who>) {
        let lib = self.g.lib;
        let from = if uid == 0 {
            Who::Hero(seat)
        } else {
            Who::Unit(uid)
        };
        // Either side may have left play in the meantime.
        let standing = |g: &Duel, who: Who| match who {
            Who::Hero(_) => true,
            Who::Unit(uid) => g.unit(uid).is_some_and(Unit::alive),
        };
        let Some(to) = to.filter(|&to| standing(self.g, to) && standing(self.g, from)) else {
            return;
        };
        let keys = |g: &Duel, who: Who| match who {
            Who::Hero(s) if g.player(s).armed() => lib[g.player(s).weapon.def].keys,
            Who::Hero(_) => Keys::empty(),
            Who::Unit(uid) => g.unit(uid).map_or(Keys::empty(), Unit::abilities),
        };
        // Both blows land at once, so read the reply before dealing damage.
        let n = self.g.might(from);
        let (mine, theirs) = (keys(self.g, from), keys(self.g, to));
        let reply = match to {
            Who::Unit(_) => self.g.might(to),
            Who::Hero(_) => 0,
        };
        self.damage(seat, mine, to, n);
        if uid == 0 {
            if !mine.contains(Keys::IMMUNE) {
                self.damage(1 - seat, theirs, from, reply);
            }
            let me = self.g.player_mut(seat);
            if me.armed() {
                if mine.contains(Keys::KEEN) && matches!(to, Who::Unit(_)) {
                    me.weapon.attack -= 1;
                } else {
                    me.weapon.durability -= 1;
                }
            }
        } else {
            self.damage(1 - seat, theirs, from, reply);
            self.fire_own(When::Attack, seat, uid);
        }
    }

    // The enemy's secrets react to something the acting side did.
    fn spring(&mut self, snag: Snag, t: Task) -> bool {
        let lib = self.g.lib;
        let owner = 1 - t.seat;
        let unit = t.this != 0;
        let fits = |when: Snag| match snag {
            Snag::Attack => match when {
                Snag::Attack => true,
                Snag::HeroAttacked => t.picked == Some(Who::Hero(owner)),
                Snag::HeroCharged => unit && t.picked == Some(Who::Hero(owner)),
                Snag::UnitAttacked => matches!(t.picked, Some(Who::Unit(_))),
                Snag::UnitAttacks => unit,
                _ => false,
            },
            _ => when == snag,
        };
        let mut sprung: List<CardId, SECRETS> = List::default();
        let mut i = 0;
        while i < self.g.player(owner).secrets.len() {
            let id = self.g.player(owner).secrets[i].def;
            if lib[id].trap.as_ref().is_some_and(|trap| fits(trap.when)) {
                self.reveal(owner, i);
                sprung.push(id);
            } else {
                i += 1;
            }
        }
        let mut nested = false;
        while let Some(id) = sprung.pop() {
            let trap = lib[id].trap.as_ref().expect("only traps are sprung");
            nested |= self.nest(
                &trap.effects,
                1,
                Task {
                    seat: owner,
                    it: t.this,
                    spell: true,
                    ..t
                },
            );
        }
        nested
    }

    fn reveal(&mut self, owner: u8, i: usize) {
        let card = self.g.player_mut(owner).secrets.remove(i).def;
        self.log.emit(Event::Reveal { seat: owner, card });
        self.fire(When::Reveal, owner, 0);
    }

    fn countered(&mut self, seat: u8) -> bool {
        let lib = self.g.lib;
        let waiting = |c: &Card| lib[c.def].trap.as_ref().is_some_and(|t| t.counter);
        let found = self.g.player(1 - seat).secrets.iter().position(waiting);
        found.map(|i| self.reveal(1 - seat, i)).is_some()
    }

    // A secret that refuses to let its hero die.
    fn saved(&mut self, seat: u8) -> bool {
        let lib = self.g.lib;
        let waiting = |c: &Card| {
            let trap = lib[c.def].trap.as_ref();
            trap.is_some_and(|t| t.when == Snag::Fatal)
        };
        let found = self.g.player(seat).secrets.iter().position(waiting);
        found
            .map(|i| {
                self.reveal(seat, i);
                self.g.player_mut(seat).immune = true;
            })
            .is_some()
    }

    // Remove the dead together, then queue what their deaths set off.
    fn settle(&mut self) {
        let lib = self.g.lib;
        loop {
            self.g.refresh();
            for seat in [0, 1] {
                let weapon = self.g.player(seat).weapon;
                let blunt = weapon.attack <= 0 && lib[weapon.def].keys.contains(Keys::KEEN);
                if weapon.durability <= 0 || blunt {
                    self.break_weapon(seat);
                }
            }
            let mut dead: List<(u8, Unit), 14> = List::default();
            for seat in [0, 1] {
                let board = &mut self.g.player_mut(seat).board;
                let mut i = 0;
                while i < board.len() {
                    if board[i].alive() {
                        i += 1;
                    } else {
                        dead.push((seat, board.remove(i)));
                    }
                }
            }
            if dead.is_empty() {
                break;
            }
            // Oldest first, whichever side they fought for.
            dead.sort_unstable_by_key(|(_, u)| u.uid);
            for (_, u) in dead.iter() {
                self.log.emit(Event::Death {
                    unit: Who::Unit(u.uid),
                    card: u.def,
                });
            }
            for &(seat, u) in dead.iter() {
                for id in u.texts() {
                    self.queue(Task {
                        effects: &lib[id].death,
                        seat,
                        card: u.def,
                        ..Task::default()
                    });
                }
                if u.has(Keys::REGROW) {
                    let uid = self.enter(seat, u.def);
                    if let Some(new) = self.g.unit_mut(uid) {
                        new.health = 1;
                        new.keys.remove(Keys::REGROW);
                    }
                }
                self.fire_for(When::AllyDeath, seat, 0, lib[u.def].tribe);
                if seat != self.g.side {
                    self.queue_spring(&SPRING_FALLEN, 1 - seat, 0, None, u.def);
                }
            }
        }
        let lost = [0, 1].map(|s: u8| self.g.player(s).health <= 0);
        self.g.outcome = match lost {
            [false, false] => return,
            [true, true] => Outcome::Draw,
            [true, false] => Outcome::Won(1),
            [false, true] => Outcome::Won(0),
        };
        self.over();
    }

    fn over(&mut self) {
        self.g.phase = Phase::Over;
        self.g.tasks.clear();
        self.log.emit(Event::Over {
            outcome: self.g.outcome,
        });
    }

    fn pick(&mut self, seat: u8, i: usize) {
        self.g.phase = Phase::Main;
        match std::mem::take(&mut self.g.offer) {
            Offer::None => (),
            Offer::Deck(cards) => self.receive(seat, Card::new(cards[i], Origin::Deck)),
            Offer::Cards(cards, pool) => {
                self.receive(seat, Card::new(cards[i], Origin::Found(pool)));
            }
            Offer::Modes(modes, task) => {
                let mode = &modes[i];
                if let Some(aim) = mode.aim {
                    let mut aims = List::default();
                    for who in self.g.aims(seat, aim, task.spell) {
                        aims.push(who);
                    }
                    if !aims.is_empty() {
                        self.g.offer = Offer::Aims(aims, &mode.effects, task);
                        self.g.phase = Phase::Choice;
                        return;
                    }
                }
                self.nest(&mode.effects, 1, task);
            }
            Offer::Aims(aims, effects, task) => {
                let picked = Some(aims[i]);
                self.nest(effects, 1, Task { picked, ..task });
            }
        }
    }

    fn open(&mut self, seat: u8, mask: u8) {
        let g = &mut *self.g;
        let me = &mut g.players[usize::from(seat)];
        let mut rejected: List<CardId, 4> = List::default();
        for i in 0..me.hand.len() {
            if mask & (1 << i) == 0 {
                rejected.push(me.hand[i].def);
                me.hand[i].def = me.deck.pop().expect("a full deck");
            }
        }
        // A replaced card returns only after every replacement is drawn.
        for &def in rejected.iter() {
            let at = g.dice.random_range(0..=me.deck.len());
            me.deck.insert(at, def);
        }
        let last = me.hand.len() == 4;
        self.log.emit(Event::Opening {
            seat,
            replaced: rejected.len() as u8,
        });
        self.g.side = 1 - seat;
        if last {
            self.g.phase = Phase::Main;
            let coin = self.g.lib.coin;
            self.receive(seat, Card::new(coin, Origin::Known));
            self.begin();
            self.run();
        }
    }

    fn pass(&mut self) {
        self.g.ending = false;
        let seat = self.g.side;
        // Whoever was frozen before they could attack has now paid for it.
        let me = self.g.player_mut(seat);
        me.frozen &= me.swings > 0;
        me.promise = None;
        me.locked = 0;
        for u in me.board.iter_mut() {
            u.frozen &= u.swings > 0 || u.fresh;
        }
        for p in &mut self.g.players {
            (p.fleeting, p.immune) = (0, false);
            for u in p.board.iter_mut() {
                u.fleeting = 0;
                u.brief = Keys::empty();
            }
        }
        while let Some(slot) = self.g.player(seat).board.iter().position(|u| u.loan) {
            self.g.player_mut(seat).board[slot].loan = false;
            self.steal(seat, slot, false);
        }
        if self.g.turn >= TURNS {
            self.g.outcome = Outcome::Draw;
            return self.over();
        }
        self.g.side = 1 - seat;
        self.begin();
    }

    fn begin(&mut self) {
        self.g.turn += 1;
        let (seat, turn) = (self.g.side, self.g.turn);
        let me = self.g.player_mut(seat);
        me.crystals = (me.crystals + 1).min(CRYSTALS);
        me.locked = std::mem::take(&mut me.owed).min(me.crystals);
        me.mana = me.crystals - me.locked;
        me.powered = false;
        (me.spells, me.played, me.swings) = (0, 0, 0);
        for u in me.board.iter_mut() {
            u.fresh = false;
            u.swings = 0;
        }
        self.log.emit(Event::Turn { seat, turn });
        self.draw(seat);
        self.fire(When::TurnStart, seat, 0);
    }
}
