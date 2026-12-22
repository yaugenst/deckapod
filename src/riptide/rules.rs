//! What happens after a move: the turn, the stack, combat and effects.
use super::{
    Action, Aims, Boost, Card, Choice, Event, HAND, Item, Keys, Log, Outcome, Perm, Riptide, Step,
    TURNS, Who,
    cards::{Act, Amount, CardId, Cost, Effect, Filter, Kind, To, What, When},
};
use crate::list::List;
use rand::seq::SliceRandom;

impl Riptide {
    /// Play a move from `actions`, then everything that follows from it until
    /// somebody has a choice again.
    pub fn apply<L: Log>(&mut self, action: Action, log: &mut L) {
        let Some(seat) = self.actor() else { return };
        let me = usize::from(seat);
        match action {
            Action::Keep => {
                if self.side == self.first {
                    self.side = 1 - self.first;
                } else {
                    self.dawn(self.first, log);
                }
            }
            Action::Again => {
                self.players[me].again += 1;
                self.deal(me, HAND - usize::from(self.players[me].again));
                log.note(|| Event::Shuffle { seat });
            }
            Action::Land(i) => {
                let card = self.players[me].hand.remove(i.into()).def;
                let def = self.card(card);
                self.players[me].landed = true;
                self.add_land(me, def.land, def.slow);
                log.note(|| Event::Land { seat, card });
            }
            Action::Cast(i, aims) => {
                let card = self.players[me].hand.remove(i.into()).def;
                self.pay(me, &self.card(card).cost);
                self.uids += 1;
                let item = Item {
                    uid: self.uids,
                    seat,
                    def: card,
                    aims,
                    ..Item::default()
                };
                self.stack.push(item);
                log.note(|| Event::Cast {
                    item: Who::Item(item.uid),
                    seat,
                    card,
                    aims,
                });
                if self.card(card).is_spell() {
                    self.stir_all(me, When::Cast, 0);
                }
                self.ask(1 - seat, 1);
            }
            Action::Use(uid, aims) => self.activate(me, uid, aims, log),
            Action::Attack(uid) => {
                self.cursor = self.place(me, uid) + 1;
                if let Some(p) = self.find_mut(uid) {
                    p.attacking = true;
                }
            }
            Action::Block(uid, attacker) => {
                self.cursor = self.place(me, uid) + 1;
                if let Some(p) = self.find_mut(uid) {
                    p.blocks = attacker;
                }
            }
            Action::Pick(i) => self.picked(me, i, log),
            Action::Pass if self.asking => {
                self.passes += 1;
                self.asked = 1 - self.asked;
            }
            Action::Pass => self.next(log),
        }
        self.settle(log);
    }

    fn place(&self, seat: usize, uid: u16) -> u8 {
        let at = self.players[seat].field.iter().position(|p| p.uid == uid);
        at.unwrap_or_default() as u8
    }
    fn ask(&mut self, seat: u8, passes: u8) {
        self.asking = true;
        self.asked = seat;
        self.passes = passes;
    }
    fn finish<L: Log>(&mut self, outcome: Outcome, log: &mut L) {
        self.outcome = outcome;
        self.step = Step::Over;
        self.asking = false;
        self.choice = Choice::None;
        log.note(|| Event::Over { outcome });
    }

    /// Carry on until a player has something to decide. Whoever could only let
    /// it be is not asked.
    fn settle<L: Log>(&mut self, log: &mut L) {
        loop {
            if matches!(self.step, Step::Over | Step::Opening) {
                return;
            }
            if self.choice != Choice::None {
                let Some(only) = self.obvious() else { return };
                self.picked(self.chooser.into(), only, log);
            } else if let Some((item, at)) = self.running {
                self.carry_on(item, at, log);
            } else if self.deaths(log) {
            } else if !self.waiting.is_empty() {
                let item = self.waiting.remove(0);
                self.enlist(item, log);
            } else if self.asking {
                if self.passes < 2 {
                    if self.able(self.asked.into(), false) {
                        return;
                    }
                    self.passes += 1;
                    self.asked = 1 - self.asked;
                    continue;
                }
                self.asking = false;
                match self.stack.pop() {
                    Some(item) => self.resolve(item, log),
                    None => self.next(log),
                }
            } else if !self.stack.is_empty() {
                self.ask(self.side, 0);
            } else {
                match self.step {
                    Step::Main | Step::Late => {
                        if self.able(self.side.into(), true) {
                            return;
                        }
                        self.next(log);
                    }
                    Step::Attack => {
                        let field = &self.players[usize::from(self.side)].field;
                        if (field.iter().skip(self.cursor.into())).any(Perm::may_attack) {
                            return;
                        }
                        self.next(log);
                    }
                    Step::Block => {
                        let mut any = false;
                        self.blocks(|_, _| any = true);
                        if any {
                            return;
                        }
                        self.next(log);
                    }
                    // Whoever's turn it is had its say before the attack and
                    // before the turn ended.
                    Step::Charge | Step::End => self.ask(1 - self.side, 1),
                    Step::Clash => self.ask(self.side, 0),
                    Step::Opening | Step::Over => return,
                }
            }
        }
    }

    /// The current step is done.
    fn next<L: Log>(&mut self, log: &mut L) {
        let me = usize::from(self.side);
        self.cursor = 0;
        self.step = match self.step {
            // A second main phase only follows when there was a first attack to
            // think about.
            Step::Main if self.players[me].field.iter().any(Perm::may_attack) => Step::Attack,
            Step::Main => Step::End,
            Step::Attack => {
                let mut uids = List::<u16, { super::FIELD }>::default();
                for p in self.players[me].field.iter_mut().filter(|p| p.attacking) {
                    p.tapped = !p.has(Keys::VIGILANCE);
                    uids.push(p.uid);
                }
                if uids.is_empty() {
                    Step::Late
                } else {
                    log.note(|| Event::Attack {
                        units: uids.iter().map(|&uid| Who::Card(uid)).collect(),
                    });
                    for &uid in uids.iter() {
                        self.stir(uid, When::Attacks);
                    }
                    Step::Charge
                }
            }
            Step::Charge if self.players[me].field.iter().any(|p| p.attacking) => Step::Block,
            Step::Block => {
                self.settle_blocks(log);
                Step::Clash
            }
            Step::Charge | Step::Clash => {
                self.combat(log);
                Step::Late
            }
            Step::Late => Step::End,
            Step::End => return self.dusk(log),
            Step::Opening | Step::Over => return,
        };
    }

    fn dawn<L: Log>(&mut self, seat: u8, log: &mut L) {
        self.turn += 1;
        if self.turn > TURNS {
            return self.finish(Outcome::Draw, log);
        }
        self.side = seat;
        self.step = Step::Main;
        let (me, turn) = (usize::from(seat), self.turn);
        log.note(|| Event::Turn { seat, turn });
        let player = &mut self.players[me];
        player.open = player.lands;
        player.landed = false;
        for p in player.field.iter_mut() {
            p.tapped &= p.frozen;
            p.frozen = false;
            p.fresh = false;
        }
        self.stir_all(me, When::Dawn, 0);
        if turn > 1 {
            self.draw(me, 1, log);
        }
    }

    /// The turn ends: down to seven cards, and what lasted until now is over.
    fn dusk<L: Log>(&mut self, log: &mut L) {
        let me = usize::from(self.side);
        let extra = self.players[me].hand.len().saturating_sub(HAND);
        if extra > 0 {
            self.chooser = self.side;
            self.choice = Choice::Discard(extra as u8);
            return;
        }
        for p in self.players.iter_mut().flat_map(|p| p.field.iter_mut()) {
            p.damage = 0;
            p.brief = Boost::default();
        }
        self.fog = false;
        self.dawn(1 - self.side, log);
    }

    fn settle_blocks<L: Log>(&mut self, log: &mut L) {
        let [attacker, defender] = self.sides();
        let mut pairs = List::<(u16, u16), { super::FIELD }>::default();
        for i in 0..self.players[attacker].field.len() {
            let a = self.players[attacker].field[i];
            let blockers = &mut self.players[defender].field;
            let n = blockers.iter().filter(|p| p.blocks == a.uid).count();
            let through = !a.attacking || n == 0 || n == 1 && a.has(Keys::MENACE);
            for p in blockers.iter_mut().filter(|p| p.blocks == a.uid) {
                if through {
                    p.blocks = 0;
                } else {
                    pairs.push((p.uid, a.uid));
                }
            }
            self.players[attacker].field[i].blocked = !through;
        }
        if !pairs.is_empty() {
            log.note(|| Event::Block {
                pairs: pairs
                    .iter()
                    .map(|&(b, a)| (Who::Card(b), Who::Card(a)))
                    .collect(),
            });
        }
    }
    fn sides(&self) -> [usize; 2] {
        [self.side.into(), (1 - self.side).into()]
    }

    /// Those with first strike deal their damage first. Whoever that kills
    /// deals none.
    fn combat<L: Log>(&mut self, log: &mut L) {
        if !self.fog {
            for early in [true, false] {
                self.strike(early, log);
                self.deaths(log);
            }
        }
        for p in self.players.iter_mut().flat_map(|p| p.field.iter_mut()) {
            p.attacking = false;
            p.blocked = false;
            p.blocks = 0;
        }
    }
    fn strike<L: Log>(&mut self, early: bool, log: &mut L) {
        let [attacker, defender] = self.sides();
        let mut hits = List::<(u16, Option<u16>, i16), 64>::default();
        for a in self.players[attacker].field.iter().filter(|a| a.attacking) {
            let mut left = a.power().max(0);
            let mut blockers = List::<Perm, { super::FIELD }>::default();
            for p in self.players[defender].field.iter() {
                if p.blocks == a.uid {
                    if p.has(Keys::FIRST_STRIKE) == early && p.power() > 0 {
                        hits.push((p.uid, Some(a.uid), p.power()));
                    }
                    blockers.push(*p);
                }
            }
            if a.has(Keys::FIRST_STRIKE) != early || left == 0 {
                continue;
            }
            if !a.blocked {
                hits.push((a.uid, None, left));
                continue;
            }
            // Kill as many as possible, the easy ones first.
            let need = |p: &Perm| {
                let left = p.left().max(1);
                if a.has(Keys::DEATHTOUCH) { 1 } else { left }
            };
            blockers.sort_by_key(|p| need(p));
            for (i, p) in blockers.iter().enumerate() {
                let last = i + 1 == blockers.len() && !a.has(Keys::TRAMPLE);
                let n = if last { left } else { left.min(need(p)) };
                if n > 0 {
                    hits.push((a.uid, Some(p.uid), n));
                }
                left -= n;
            }
            if left > 0 && a.has(Keys::TRAMPLE) {
                hits.push((a.uid, None, left));
            }
        }
        for &(from, to, n) in hits.iter() {
            let who = to.map_or(Who::Player(defender as u8), Who::Card);
            self.hurt(Some(from), who, n, true, log);
            if to.is_none() {
                self.stir(from, When::Hits);
            }
        }
    }

    /// Damage from something on the table, or from a spell.
    fn hurt<L: Log>(&mut self, from: Option<u16>, to: Who, n: i16, combat: bool, log: &mut L) {
        if n <= 0 {
            return;
        }
        let source = from
            .and_then(|uid| self.find(uid))
            .map(|(s, p)| (s, p.abilities()));
        let (seat, keys) = source.unwrap_or_default();
        match to {
            Who::Player(p) => self.players[usize::from(p)].life -= n,
            Who::Card(uid) => {
                let Some(p) = self.find_mut(uid) else { return };
                p.damage += n;
                p.doomed |= keys.contains(Keys::DEATHTOUCH);
            }
            _ => return,
        }
        log.note(|| Event::Damage {
            from: from.map(Who::Card),
            to,
            n,
            combat,
        });
        if keys.contains(Keys::LIFELINK) {
            self.life(seat, n, log);
        }
    }
    fn life<L: Log>(&mut self, seat: usize, n: i16, log: &mut L) {
        if n != 0 {
            self.players[seat].life += n;
            let to = Who::Player(seat as u8);
            log.note(|| {
                if n > 0 {
                    Event::Heal { to, n }
                } else {
                    Event::Lose { to, n: -n }
                }
            });
        }
    }

    pub(super) fn draw<L: Log>(&mut self, seat: usize, n: u8, log: &mut L) {
        for _ in 0..n {
            let player = &mut self.players[seat];
            let Some(def) = player.deck.pop() else {
                player.dry = true;
                return;
            };
            player.top = player.top.saturating_sub(1);
            player.sunk = player.sunk.min(player.deck.len() as u8);
            log.note(|| Event::Draw {
                seat: seat as u8,
                card: Some(def),
            });
            self.take(seat, def, false);
        }
    }
    /// Into the hand. A hand without room loses the card.
    pub(super) fn take(&mut self, seat: usize, def: CardId, known: bool) {
        let player = &mut self.players[seat];
        if !player.hand.push(Card { def, known }) {
            player.grave.push(def);
        }
    }
    fn add_land(&mut self, seat: usize, land: u8, tapped: bool) {
        let player = &mut self.players[seat];
        player.lands[usize::from(land)] += 1;
        player.open[usize::from(land)] += u8::from(!tapped);
    }

    fn activate<L: Log>(&mut self, me: usize, uid: u16, aims: Aims, log: &mut L) {
        let Some((_, &p)) = self.find(uid) else {
            return;
        };
        let Some((at, ability)) = self.usable(me, &p) else {
            return;
        };
        self.pay(me, &ability.cost);
        self.uids += 1;
        let item = Item {
            uid: self.uids,
            seat: me as u8,
            def: p.def,
            ability: Some(at),
            this: uid,
            aims,
        };
        if ability.tap
            && let Some(p) = self.find_mut(uid)
        {
            p.tapped = true;
        }
        self.stack.push(item);
        self.stirs(&item, log);
        if ability.sacrifice {
            self.kill(uid, log);
        }
        self.ask(1 - item.seat, 1);
    }
    fn stirs<L: Log>(&self, item: &Item, log: &mut L) {
        log.note(|| Event::Trigger {
            item: Who::Item(item.uid),
            seat: item.seat,
            card: item.def,
            unit: Who::Card(item.this),
            aims: item.aims,
        });
    }

    /// Abilities of one permanent that go off now.
    fn stir(&mut self, uid: u16, when: When) {
        if let Some((seat, &p)) = self.find(uid) {
            self.stir_card(seat, &p, when);
        }
    }
    fn stir_card(&mut self, seat: usize, p: &Perm, when: When) {
        for (i, ability) in self.card(p.def).abilities.iter().enumerate() {
            if ability.when == when {
                self.uids += 1;
                self.waiting.push(Item {
                    uid: self.uids,
                    seat: seat as u8,
                    def: p.def,
                    ability: Some(i as u8),
                    this: p.uid,
                    aims: [None; 2],
                });
            }
        }
    }
    /// Abilities of everything a player has on the table, `except` for one.
    fn stir_all(&mut self, seat: usize, when: When, except: u16) {
        for i in 0..self.players[seat].field.len() {
            let p = self.players[seat].field[i];
            if p.uid != except {
                self.stir_card(seat, &p, when);
            }
        }
    }
    /// An ability that went off joins the stack. It is lost when there is
    /// nothing it could aim at.
    fn enlist<L: Log>(&mut self, mut item: Item, log: &mut L) {
        if let [filter, ..] = self.aims(&item) {
            let mut options = List::default();
            self.options(filter, item.seat.into(), item.this, &mut options);
            match *options {
                [] => return,
                [only] => item.aims[0] = Some(only),
                _ => {
                    self.chooser = item.seat;
                    self.choice = Choice::Aim(item);
                    return;
                }
            }
        }
        if self.stack.push(item) {
            self.stirs(&item, log);
        }
    }

    fn resolve<L: Log>(&mut self, mut item: Item, log: &mut L) {
        let (def, seat) = (self.card(item.def), usize::from(item.seat));
        let filters = self.aims(&item);
        for (aim, filter) in item.aims.iter_mut().zip(filters) {
            *aim = aim.filter(|&who| self.may_aim(filter, seat, item.this, who));
        }
        if !filters.is_empty() && item.aims == [None; 2] {
            log.note(|| Event::Fizzle {
                item: Who::Item(item.uid),
                seat: item.seat,
                card: item.def,
            });
            if item.ability.is_none() {
                self.players[seat].grave.push(item.def);
            }
            return;
        }
        log.note(|| Event::Resolve {
            item: Who::Item(item.uid),
            seat: item.seat,
            card: item.def,
        });
        if item.ability.is_some() || def.is_spell() {
            self.running = Some((item, 0));
        } else {
            let host = match item.aims[0] {
                Some(Who::Card(uid)) => uid,
                _ => 0,
            };
            self.enter(seat, item.def, host, log);
        }
    }

    fn enter<L: Log>(&mut self, seat: usize, card: CardId, host: u16, log: &mut L) {
        let def = self.card(card);
        self.uids += 1;
        let mut perm = Perm::new(self.uids, card, def);
        perm.host = host;
        if !self.players[seat].field.push(perm) {
            if !def.token {
                self.players[seat].grave.push(card);
            }
            return;
        }
        self.refresh();
        log.note(|| Event::Summon {
            unit: Who::Card(perm.uid),
            seat: seat as u8,
            card,
        });
        self.stir_card(seat, &perm, When::Enters);
        if perm.creature() {
            self.stir_all(seat, When::Joins, perm.uid);
        }
    }

    /// Recompute what permanents lend each other.
    pub(super) fn refresh(&mut self) {
        for seat in 0..2 {
            for i in 0..self.players[seat].field.len() {
                self.players[seat].field[i].lent = Boost::default();
                self.players[seat].field[i].held = false;
            }
        }
        for seat in 0..2 {
            for i in 0..self.players[seat].field.len() {
                let from = self.players[seat].field[i];
                let Some(lend) = &self.card(from.def).lend else {
                    continue;
                };
                for (side, player) in self.players.iter_mut().enumerate() {
                    for p in player.field.iter_mut().filter(|p| p.creature()) {
                        let reached = if from.host == 0 {
                            side == seat && !(lend.other && p.uid == from.uid)
                        } else {
                            p.uid == from.host
                        };
                        if reached {
                            p.lent.power += lend.power;
                            p.lent.toughness += lend.toughness;
                            p.lent.keys |= lend.keys;
                            p.held |= lend.held;
                        }
                    }
                }
            }
        }
    }

    /// Off the table, wherever it goes next.
    fn lift(&mut self, uid: u16) -> Option<(usize, Perm)> {
        let (seat, _) = self.find(uid)?;
        let at = self.place(seat, uid);
        let perm = self.players[seat].field.remove(at.into());
        self.refresh();
        Some((seat, perm))
    }
    fn kill<L: Log>(&mut self, uid: u16, log: &mut L) {
        let Some((seat, perm)) = self.lift(uid) else {
            return;
        };
        if !self.card(perm.def).token {
            self.players[seat].grave.push(perm.def);
        }
        log.note(|| Event::Death {
            unit: Who::Card(uid),
            card: perm.def,
            seat: seat as u8,
        });
        if perm.creature() {
            self.stir_card(seat, &perm, When::Dies);
            self.stir_all(seat, When::Falls, 0);
        }
    }

    /// Whatever can't stay on the table leaves, and a player without life or
    /// cards has lost. True when anything happened.
    fn deaths<L: Log>(&mut self, log: &mut L) -> bool {
        let lost = |p: &super::Player| p.life <= 0 || p.dry;
        let outcome = match [lost(&self.players[0]), lost(&self.players[1])] {
            [false, false] => None,
            [true, true] => Some(Outcome::Draw),
            [first, _] => Some(Outcome::Won(u8::from(first))),
        };
        if let Some(outcome) = outcome {
            if self.step != Step::Over {
                self.finish(outcome, log);
            }
            return true;
        }
        let mut gone = List::<u16, { 2 * super::FIELD }>::default();
        for p in self.players.iter().flat_map(|p| p.field.iter()) {
            let dead = p.creature() && (p.left() <= 0 || p.doomed);
            if dead || p.host != 0 && self.find(p.host).is_none() {
                gone.push(p.uid);
            }
        }
        for &uid in gone.iter() {
            self.kill(uid, log);
        }
        !gone.is_empty()
    }

    /// The next effect of whatever is happening.
    fn carry_on<L: Log>(&mut self, item: Item, at: u8, log: &mut L) {
        let effects = self.effects(&item);
        let Some(effect) = effects.get(usize::from(at)) else {
            self.running = None;
            if item.ability.is_none() {
                self.players[usize::from(item.seat)].grave.push(item.def);
            }
            return;
        };
        self.running = Some((item, at + 1));
        self.effect(&item, effect, log);
    }

    fn effect<L: Log>(&mut self, item: &Item, effect: &Effect, log: &mut L) {
        let seat = usize::from(item.seat);
        let mut reached = List::<Who, 48>::default();
        match effect.to {
            To::Aim => {
                item.aims[0].map(|who| reached.push(who));
            }
            To::Second => {
                item.aims[1].map(|who| reached.push(who));
            }
            To::This => {
                reached.push(Who::Card(item.this));
            }
            To::You => {
                reached.push(Who::Player(item.seat));
            }
            To::Opponent => {
                reached.push(Who::Player(1 - item.seat));
            }
            To::All(filter) => {
                for (owner, player) in self.players.iter().enumerate() {
                    for p in player.field.iter() {
                        if self.fits(&filter, seat, item.this, owner, p) {
                            reached.push(Who::Card(p.uid));
                        }
                    }
                    let who = Who::Player(owner as u8);
                    if self.may_aim(&filter, seat, item.this, who) {
                        reached.push(who);
                    }
                }
            }
        }
        match effect.act {
            Act::Fog => {
                self.fog = true;
                log.note(|| Event::Fog);
            }
            Act::Fight => {
                if let [Some(Who::Card(a)), Some(Who::Card(b))] = item.aims {
                    let power = |uid| self.find(uid).map_or(0, |(_, p)| p.power());
                    let (x, y) = (power(a), power(b));
                    self.hurt(Some(a), Who::Card(b), x, false, log);
                    self.hurt(Some(b), Who::Card(a), y, false, log);
                }
            }
            act => {
                for &who in reached.iter() {
                    self.touch(item, act, who, log);
                }
            }
        }
    }

    /// One effect on one thing.
    fn touch<L: Log>(&mut self, item: &Item, act: Act, who: Who, log: &mut L) {
        match who {
            Who::Player(p) => self.touch_player(item, act, p.into(), log),
            Who::Card(uid) => self.touch_card(item, act, uid, log),
            Who::Item(uid) => {
                if let Act::Counter { unless } = act {
                    self.counter(uid, unless, log);
                }
            }
            Who::Buried(def) => {
                let seat = usize::from(item.seat);
                let grave = &mut self.players[seat].grave;
                if let Some(at) = grave.iter().rposition(|&c| c == def) {
                    grave.remove(at);
                    self.take(seat, def, true);
                    log.note(|| Event::Salvage {
                        seat: item.seat,
                        card: def,
                    });
                }
            }
        }
    }
    fn touch_player<L: Log>(&mut self, item: &Item, act: Act, to: usize, log: &mut L) {
        let seat = to as u8;
        match act {
            Act::Damage { n } => {
                let n = self.amount(n, item);
                let from = item.ability.map(|_| item.this);
                self.hurt(from, Who::Player(seat), n, false, log);
            }
            Act::Gain { n } => self.life(to, self.amount(n, item), log),
            Act::Lose { n } => self.life(to, -self.amount(n, item), log),
            Act::Draw { n } => self.draw(to, n, log),
            Act::Discard { n } => {
                let n = n.min(self.players[to].hand.len() as u8);
                if n > 0 {
                    self.chooser = seat;
                    self.choice = Choice::Discard(n);
                }
            }
            Act::Sacrifice => {
                if self.players[to].creatures().next().is_some() {
                    self.chooser = seat;
                    self.choice = Choice::Sacrifice;
                }
            }
            Act::Scry { n } => {
                let player = &mut self.players[to];
                let left = n.min(player.deck.len() as u8);
                player.top = player.top.max(left);
                if left > 0 {
                    self.chooser = seat;
                    self.choice = Choice::Scry { left, kept: 0 };
                }
            }
            Act::Token { card, n } => {
                for _ in 0..n {
                    self.enter(to, card.id, 0, log);
                }
            }
            Act::Settle => self.fetch(to, log),
            _ => {}
        }
    }
    /// The answer to a choice that is none.
    fn obvious(&self) -> Option<u8> {
        let me = &self.players[usize::from(self.chooser)];
        let only = match self.choice {
            Choice::Discard(n) => {
                let same = me.hand.iter().all(|c| c.def == me.hand[0].def);
                (same || usize::from(n) >= me.hand.len()).then_some(0)
            }
            Choice::Sacrifice if me.creatures().count() == 1 => {
                me.field.iter().position(Perm::creature)
            }
            _ => None,
        };
        only.map(|i| i as u8)
    }
    fn touch_card<L: Log>(&mut self, item: &Item, act: Act, uid: u16, log: &mut L) {
        match act {
            Act::Damage { n } => {
                let n = self.amount(n, item);
                let from = item.ability.map(|_| item.this);
                self.hurt(from, Who::Card(uid), n, false, log);
            }
            Act::Destroy => self.kill(uid, log),
            Act::Exile => {
                if let Some((_, p)) = self.lift(uid) {
                    log.note(|| Event::Exile {
                        unit: Who::Card(uid),
                        card: p.def,
                    });
                }
            }
            Act::Bounce => {
                if let Some((seat, p)) = self.lift(uid) {
                    log.note(|| Event::Return {
                        unit: Who::Card(uid),
                        card: p.def,
                    });
                    if !self.card(p.def).token {
                        self.take(seat, p.def, true);
                    }
                }
            }
            Act::Pump {
                power,
                toughness,
                keys,
            } => self.change(uid, log, |p| {
                p.brief.power += power;
                p.brief.toughness += toughness;
                p.brief.keys |= keys;
            }),
            Act::Grow { n } => self.change(uid, log, |p| p.grown += i16::from(n)),
            Act::Tap | Act::Freeze => {
                if let Some(p) = self.find_mut(uid) {
                    p.tapped = true;
                    p.frozen |= act == Act::Freeze;
                    let unit = Who::Card(uid);
                    log.note(|| {
                        if act == Act::Freeze {
                            Event::Freeze { unit }
                        } else {
                            Event::Tap { unit }
                        }
                    });
                }
            }
            _ => {}
        }
    }
    fn change<L: Log>(&mut self, uid: u16, log: &mut L, how: impl FnOnce(&mut Perm)) {
        if let Some(p) = self.find_mut(uid) {
            let (power, toughness) = (p.power(), p.toughness());
            how(p);
            let (attack, health) = (p.power() - power, p.toughness() - toughness);
            let unit = Who::Card(uid);
            log.note(|| Event::Buff {
                unit,
                attack,
                health,
            });
        }
    }
    fn counter<L: Log>(&mut self, uid: u16, unless: u8, log: &mut L) {
        let Some(at) = self.stack.iter().position(|i| i.uid == uid) else {
            return;
        };
        let target = self.stack[at];
        let owner = usize::from(target.seat);
        // Whoever can pay does.
        if unless > 0 && self.players[owner].mana() >= unless {
            let cost = Cost {
                any: unless,
                ..Cost::default()
            };
            self.pay(owner, &cost);
            return log.note(|| Event::Paid {
                item: Who::Item(uid),
                seat: target.seat,
                n: unless,
            });
        }
        self.stack.remove(at);
        self.players[owner].grave.push(target.def);
        log.note(|| Event::Counter {
            item: Who::Item(uid),
            seat: target.seat,
            card: target.def,
        });
    }
    /// A basic land from the deck, of the color this player has least of.
    fn fetch<L: Log>(&mut self, seat: usize, log: &mut L) {
        let player = &self.players[seat];
        let basic = |c: &CardId| {
            let def = self.lib.card(*c);
            def.kind == Kind::Land && self.lib.basic[usize::from(def.land)]
        };
        let lands = player.deck.iter().enumerate().filter(|(_, c)| basic(c));
        let has = |c: &CardId| player.lands[usize::from(self.lib.card(*c).land)];
        let best = lands.min_by_key(|(_, c)| has(c)).map(|(i, &c)| (i, c));
        if let Some((at, card)) = best {
            self.players[seat].deck.remove(at);
            self.add_land(seat, self.lib.card(card).land, true);
            log.note(|| Event::Settle {
                seat: seat as u8,
                card,
            });
        }
        let player = &mut self.players[seat];
        player.deck.shuffle(&mut self.dice);
        (player.top, player.sunk) = (0, 0);
    }
    fn amount(&self, n: Amount, item: &Item) -> i16 {
        match n {
            Amount::Fixed(n) => n,
            Amount::Each { each } => self.count(&each, item.seat.into(), item.this),
        }
    }
    pub(super) fn count(&self, filter: &Filter, seat: usize, this: u16) -> i16 {
        if filter.what == What::Buried {
            let grave = self.players[seat].grave.iter();
            return grave
                .filter(|&&c| self.card(c).kind == Kind::Creature)
                .count() as i16;
        }
        let sides = self.players.iter().enumerate();
        let all = sides.flat_map(|(s, p)| p.field.iter().map(move |p| (s, p)));
        all.filter(|(s, p)| self.fits(filter, seat, this, *s, p))
            .count() as i16
    }

    /// An answer to the pending choice.
    fn picked<L: Log>(&mut self, me: usize, i: u8, log: &mut L) {
        let seat = me as u8;
        match std::mem::take(&mut self.choice) {
            Choice::None => {}
            Choice::Discard(left) => {
                let card = self.players[me].hand.remove(i.into()).def;
                self.players[me].grave.push(card);
                log.note(|| Event::Discard { seat, card });
                if left > 1 && !self.players[me].hand.is_empty() {
                    self.choice = Choice::Discard(left - 1);
                }
            }
            Choice::Scry { left, mut kept } => {
                let player = &mut self.players[me];
                let sunk = i == 1;
                if sunk {
                    let card = player
                        .deck
                        .remove(player.deck.len() - 1 - usize::from(kept));
                    player.deck.insert(0, card);
                    player.top = player.top.saturating_sub(1);
                    player.sunk += 1;
                } else {
                    kept += 1;
                }
                log.note(|| Event::Scry { seat, sunk });
                if left > 1 {
                    self.choice = Choice::Scry {
                        left: left - 1,
                        kept,
                    };
                }
            }
            Choice::Sacrifice => {
                let uid = self.players[me].field[usize::from(i)].uid;
                self.kill(uid, log);
            }
            Choice::Aim(mut item) => {
                let mut options = List::default();
                self.options(&self.aims(&item)[0], me, item.this, &mut options);
                item.aims[0] = Some(options[usize::from(i)]);
                if self.stack.push(item) {
                    self.stirs(&item, log);
                }
            }
        }
    }
}
