//! Resolution. One queue holds everything that still has to happen, so order
//! is explicit: a card's own effects first, then triggers in the order they
//! went off. Deaths are settled together after each entry finishes.
use super::{cards::*, *};
use anyhow::{Result, ensure};
use rand::{Rng, seq::IndexedRandom};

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
        card: CardId,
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
            Action::Play(i, target) => {
                let def = self.g.player(seat).hand[usize::from(i)].def;
                let cost = self.g.cost(seat, def);
                let me = self.g.player_mut(seat);
                me.hand.remove(usize::from(i));
                me.mana -= cost;
                let card = &lib[def];
                self.log.emit(Event::Play {
                    seat,
                    card: def,
                    target,
                });
                let mut this = 0;
                if card.kind == Kind::Unit {
                    this = self.summon(seat, def);
                } else {
                    self.g.player_mut(seat).spells += 1;
                }
                self.queue(Task {
                    effects: &card.play,
                    seat,
                    this,
                    picked: target,
                    ..Task::default()
                });
                if card.kind == Kind::Spell {
                    self.fire(When::Cast, seat, 0);
                }
            }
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
            Action::Attack(uid, to) => self.attack(seat, uid, to),
            Action::End => {
                self.fire(When::TurnEnd, seat, 0);
                self.g.ending = true;
            }
        }
        self.run();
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
        let n = |g: &Duel, n: Amount| g.amount(n, seat, t.this);
        match effect {
            Effect::Damage { n: amount, to } => {
                let n = n(self.g, *amount);
                for who in self.targets(*to, t).iter() {
                    self.damage(seat, t.this, *who, n);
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
                    let Who::Unit(uid) = *who else { continue };
                    let Some(u) = self.g.unit_mut(uid) else {
                        continue;
                    };
                    *(if *fleeting {
                        &mut u.fleeting
                    } else {
                        &mut u.attack
                    }) += attack;
                    u.health += health;
                    u.max += health;
                    u.keys |= *keys;
                    self.log.emit(Event::Buff {
                        unit: *who,
                        attack,
                        health,
                    });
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
                    if let Who::Unit(uid) = *who
                        && let Some(u) = self.g.unit_mut(uid)
                    {
                        u.frozen = true;
                        self.log.emit(Event::Freeze { unit: *who });
                    }
                }
            }
            Effect::Silence(to) => {
                let lib = self.g.lib;
                for who in self.targets(*to, t).iter() {
                    if let Who::Unit(uid) = *who
                        && let Some(u) = self.g.unit_mut(uid)
                    {
                        let def = &lib[u.def];
                        u.silent = true;
                        u.frozen = false;
                        u.keys = Keys::empty();
                        (u.attack, u.fleeting, u.max) = (def.attack, 0, def.health);
                        u.health = u.health.min(u.max);
                        self.log.emit(Event::Silence { unit: *who });
                    }
                }
            }
            Effect::Return(to) => {
                for who in self.targets(*to, t).iter() {
                    if let Who::Unit(uid) = *who
                        && let Some((owner, slot)) = self.g.find(uid)
                    {
                        let unit = self.g.player_mut(owner).board.remove(slot);
                        self.log.emit(Event::Return { unit: *who });
                        self.receive(owner, unit.def, Origin::Known);
                    }
                }
            }
            Effect::Draw(amount) => {
                for _ in 0..n(self.g, *amount) {
                    self.draw(seat);
                }
            }
            Effect::Summon { card, n: amount } => {
                for _ in 0..n(self.g, *amount) {
                    self.summon(seat, card.id);
                }
            }
            Effect::Gain { card, n: amount } => {
                for _ in 0..n(self.g, *amount) {
                    self.receive(seat, card.id, Origin::Known);
                }
            }
            Effect::Discover(pool) => {
                let mut offer = List::default();
                let lib = self.g.lib;
                for &id in lib.pools[usize::from(pool.index)].choose_multiple(&mut self.g.dice, 3) {
                    offer.push(id);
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
                me.crystals = (me.crystals + n).min(CRYSTALS);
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
                let met = n(self.g, *have) >= *at_least;
                return self.nest(if met { then } else { otherwise }, 1, t);
            }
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

    fn targets(&mut self, to: Target, t: Task) -> List<Who, 16> {
        let mut out = List::default();
        let unit = |uid: u16| (uid != 0).then_some(Who::Unit(uid));
        let single = match to {
            Target::Picked => t.picked,
            Target::This => unit(t.this),
            Target::It => unit(t.it),
            Target::Hero => Some(Who::Hero(t.seat)),
            Target::EnemyHero => Some(Who::Hero(1 - t.seat)),
            Target::Neighbors => {
                if let Some((seat, slot)) = self.g.find(t.this) {
                    let board = &self.g.player(seat).board;
                    for i in [slot.wrapping_sub(1), slot + 1] {
                        if let Some(u) = board.get(i) {
                            out.push(Who::Unit(u.uid));
                        }
                    }
                }
                None
            }
            Target::All(f) | Target::Random(f) => {
                for who in self.g.everyone(t.seat) {
                    if self.g.fits(f, t.seat, t.this, who) {
                        out.push(who);
                    }
                }
                if matches!(to, Target::Random(_)) && !out.is_empty() {
                    let i = self.g.dice.random_range(0..out.len());
                    let who = out[i];
                    out.clear();
                    out.push(who);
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

    fn fire(&mut self, when: When, seat: u8, subject: u16) {
        let lib = self.g.lib;
        let tribe = self.g.unit(subject).and_then(|u| lib[u.def].tribe);
        self.fire_for(when, seat, subject, tribe);
    }

    fn fire_for(&mut self, when: When, seat: u8, subject: u16, tribe: Option<Tribe>) {
        let lib = self.g.lib;
        for i in 0..self.g.player(seat).board.len() {
            let u = self.g.player(seat).board[i];
            if u.silent || !u.alive() || u.uid == subject {
                continue;
            }
            for trigger in &lib[u.def].on {
                if trigger.when == when && (trigger.tribe.is_none() || trigger.tribe == tribe) {
                    self.log.emit(Event::Trigger {
                        unit: Who::Unit(u.uid),
                    });
                    self.queue(Task {
                        effects: &trigger.effects,
                        seat,
                        this: u.uid,
                        it: subject,
                        ..Task::default()
                    });
                }
            }
        }
    }

    // Triggers about the unit itself rather than its neighbors.
    fn fire_own(&mut self, when: When, seat: u8, uid: u16) {
        let lib = self.g.lib;
        let Some(u) = self.g.unit(uid).filter(|u| !u.silent && u.alive()) else {
            return;
        };
        for trigger in lib[u.def].on.iter().filter(|t| t.when == when) {
            self.log.emit(Event::Trigger {
                unit: Who::Unit(uid),
            });
            self.queue(Task {
                effects: &trigger.effects,
                seat,
                this: uid,
                ..Task::default()
            });
        }
    }

    fn damage(&mut self, seat: u8, source: u16, to: Who, n: i16) {
        if n <= 0 {
            return;
        }
        let keys = self.g.unit(source).map_or(Keys::empty(), |u| u.keys);
        match to {
            Who::Hero(s) => {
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
                if u.keys.contains(Keys::SHELL) {
                    u.keys.remove(Keys::SHELL);
                    return self.log.emit(Event::Shell { unit: to });
                }
                u.health -= n;
                u.doomed |= keys.contains(Keys::VENOM);
                self.log.emit(Event::Damage { to, n });
                self.fire_own(When::Hurt, owner, uid);
            }
        }
        if keys.contains(Keys::DRAIN) {
            self.heal(Who::Hero(seat), n);
        }
    }

    fn heal(&mut self, to: Who, n: i16) {
        let (health, max) = match to {
            Who::Hero(s) => (&mut self.g.player_mut(s).health, HEALTH),
            Who::Unit(uid) => match self.g.unit_mut(uid) {
                Some(u) => {
                    let max = u.max;
                    (&mut u.health, max)
                }
                None => return,
            },
        };
        let n = n.min(max - *health);
        if n > 0 {
            *health += n;
            self.log.emit(Event::Heal { to, n });
        }
    }

    fn armor(&mut self, seat: u8, n: i16) {
        self.g.player_mut(seat).armor += n;
        self.log.emit(Event::Armor { seat, n });
    }

    /// The new unit, or 0 when the board is full.
    fn summon(&mut self, seat: u8, def: CardId) -> u16 {
        if self.g.player(seat).board.full() {
            return 0;
        }
        self.g.next += 1;
        let uid = self.g.next;
        let card = &self.g.lib[def];
        self.g.player_mut(seat).board.push(Unit {
            uid,
            def,
            attack: card.attack,
            health: card.health,
            max: card.health,
            keys: card.keys,
            fresh: true,
            ..Unit::default()
        });
        self.log.emit(Event::Summon {
            seat,
            unit: Who::Unit(uid),
            card: def,
        });
        self.fire(When::Summon, seat, uid);
        uid
    }

    fn receive(&mut self, seat: u8, def: CardId, origin: Origin) {
        let event = if self.g.player_mut(seat).hand.push(Card { def, origin }) {
            let card = Some(def);
            if origin == Origin::Deck {
                Event::Draw { seat, card }
            } else {
                let secret = matches!(origin, Origin::Found(_));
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
            return self.receive(seat, def, Origin::Deck);
        }
        me.fatigue += 1;
        let n = me.fatigue;
        self.log.emit(Event::Fatigue { seat, n });
        self.damage(seat, 0, Who::Hero(seat), n);
    }

    fn attack(&mut self, seat: u8, uid: u16, to: Who) {
        let (_, slot) = self.g.find(uid).expect("a legal attacker is in play");
        let n = self.g.power(seat, slot);
        let unit = &mut self.g.player_mut(seat).board[slot];
        unit.swings += 1;
        unit.keys.remove(Keys::STEALTH);
        let from = Who::Unit(uid);
        self.log.emit(Event::Attack { from, to });
        // Both blows land at once, so read the reply before dealing damage.
        let reply = match to {
            Who::Hero(_) => None,
            Who::Unit(target) => self
                .g
                .find(target)
                .map(|(s, slot)| (target, self.g.power(s, slot))),
        };
        self.damage(seat, uid, to, n);
        if let Some((target, n)) = reply {
            self.damage(1 - seat, target, from, n);
        }
        self.fire_own(When::Attack, seat, uid);
    }

    // Remove the dead together, then queue what their deaths set off.
    fn settle(&mut self) {
        loop {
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
            let lib = self.g.lib;
            for (_, u) in dead.iter() {
                self.log.emit(Event::Death {
                    unit: Who::Unit(u.uid),
                    card: u.def,
                });
            }
            for &(seat, u) in dead.iter() {
                let card = &lib[u.def];
                if !u.silent {
                    self.queue(Task {
                        effects: &card.death,
                        seat,
                        ..Task::default()
                    });
                }
                if u.keys.contains(Keys::REGROW) {
                    let uid = self.summon(seat, u.def);
                    if let Some(new) = self.g.unit_mut(uid) {
                        new.health = 1;
                        new.keys.remove(Keys::REGROW);
                    }
                }
                self.fire_for(When::AllyDeath, seat, 0, card.tribe);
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
            Offer::Cards(cards, pool) => self.receive(seat, cards[i], Origin::Found(pool)),
            Offer::Modes(modes, task) => {
                self.nest(&modes[i].effects, 1, task);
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
            self.receive(seat, coin, Origin::Known);
            self.begin();
            self.run();
        }
    }

    fn pass(&mut self) {
        self.g.ending = false;
        let seat = self.g.side;
        for u in self.g.player_mut(seat).board.iter_mut() {
            u.frozen = false;
        }
        for p in &mut self.g.players {
            for u in p.board.iter_mut() {
                u.fleeting = 0;
            }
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
        me.mana = me.crystals;
        me.powered = false;
        me.spells = 0;
        for u in me.board.iter_mut() {
            u.fresh = false;
            u.swings = 0;
        }
        self.log.emit(Event::Turn { seat, turn });
        self.draw(seat);
        self.fire(When::TurnStart, seat, 0);
    }
}
