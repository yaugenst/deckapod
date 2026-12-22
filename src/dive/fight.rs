//! Fights. The crab plans, you play, the creatures act.
use super::*;

/// The last turn you can stay down without the pressure costing you health.
pub const CALM: u8 = 15;
/// Cards you can play in one turn, so that no turn lasts forever either.
const FLURRY: u8 = 99;

/// Who acts on whom while effects run. You are 0, a creature is its id.
#[derive(Clone, Copy, Default)]
struct Act {
    from: u8,
    target: Option<u8>,
    card: Option<Held>,
    /// Air the card used up.
    air: i16,
    killed: bool,
    pick: Option<(Pick, i16)>,
}

/// What a creature is about to do, as you can see it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Intent {
    /// Damage of each hit and how many hits.
    pub hit: Option<(i16, i16)>,
    pub guard: bool,
    /// Makes itself or its friends stronger.
    pub good: bool,
    /// Leaves something on you.
    pub bad: bool,
    /// Puts junk in your deck.
    pub junk: bool,
    pub call: bool,
}

impl Dive {
    pub(super) fn meet(&mut self, rank: Rank, log: &mut impl Log) {
        let mut dice = self.luck(purpose::FIGHT);
        let fits = |s: &&Shoal| s.depth == self.depth && s.rank == rank;
        let n = self.lib.shoals.iter().filter(fits).count();
        let shoal = self
            .lib
            .shoals
            .iter()
            .filter(fits)
            .nth(dice.random_range(0..n));
        let shoal = shoal.expect("the loader checked that there is one");
        self.fight = Fight {
            rank,
            before: self.you.health,
            ..Fight::default()
        };
        for &def in &shoal.defs {
            self.join(def, &mut dice);
        }
        let mut pile = List::<Held, PILE>::default();
        for item in self.deck.clone().iter() {
            let id = self.id();
            pile.push(Held {
                id,
                def: item.def,
                sharp: item.sharp,
                ..Held::default()
            });
        }
        pile.shuffle(&mut dice);
        let lib = self.lib;
        let ready = |h: &Held| {
            let face = &lib.card(h.def).faces[usize::from(h.sharp)];
            face.marks.contains(Marks::READY)
        };
        for on_top in [false, true] {
            for h in pile.iter().filter(|h| ready(h) == on_top) {
                self.fight.draw.push(*h);
            }
        }
        self.dice = dice;
        self.trigger(When::Fight, log);
        if !self.settled(log) {
            self.round(log);
        }
    }
    pub(super) fn id(&mut self) -> u8 {
        self.fight.next = self.fight.next.wrapping_add(1).max(1);
        self.fight.next
    }
    pub(super) fn join(&mut self, def: u8, dice: &mut Dice) -> Option<u8> {
        let foe = self.lib.foe(def);
        let id = self.id();
        let mut body = Body::new(dice.random_range(foe.health[0]..=foe.health[1]));
        for &(status, n) in &foe.starts {
            body.set(status, n);
        }
        let there = self.fight.foes.push(Foe {
            id,
            def,
            body,
            ..Foe::default()
        });
        there.then_some(id)
    }

    // ── The crab plans ──────────────────────────────────────────
    /// The moves a creature may use this turn.
    pub fn plans(&self, foe: &Foe) -> impl Iterator<Item = usize> + use<> {
        let moves = &self.lib.foe(foe.def).moves;
        let (foe, turn) = (*foe, self.fight.turn);
        (0..moves.len()).filter(move |&i| {
            let m = &moves[i];
            let low = m.below == 0
                || i32::from(foe.body.health) * 100
                    < i32::from(foe.body.limit) * i32::from(m.below);
            let ready = foe.rests[i] == 0 && !(m.once && foe.used & 1 << i != 0);
            ready && turn > m.from && low
        })
    }
    fn round(&mut self, log: &mut impl Log) {
        self.fight.turn = self.fight.turn.saturating_add(1);
        for foe in self.fight.foes.iter_mut() {
            foe.plan = NONE;
            foe.rests = foe.rests.map(|n| n.saturating_sub(1));
        }
        self.ask(0, log);
    }
    /// Let the crab choose for the next creature that has a choice.
    fn ask(&mut self, from: usize, log: &mut impl Log) {
        for i in from..self.fight.foes.len() {
            let foe = self.fight.foes[i];
            let mut open = self.plans(&foe);
            let first = open
                .next()
                .expect("the loader checked that one is always open");
            if open.next().is_some() {
                self.phase = Phase::Plan(i as u8);
                return;
            }
            self.set_plan(i, first as u8, log);
        }
        self.start_turn(log);
    }
    fn set_plan(&mut self, i: usize, plan: u8, log: &mut impl Log) {
        let foe = &mut self.fight.foes[i];
        foe.plan = plan;
        let on = foe.id;
        log.note(|| Event::Plan { on, plan });
    }
    pub(super) fn plan(&mut self, i: u8, plan: u8, log: &mut impl Log) {
        self.set_plan(i.into(), plan, log);
        self.ask(usize::from(i) + 1, log);
    }
    pub fn intent(&self, foe: &Foe) -> Option<Intent> {
        let m = self.lib.foe(foe.def).moves.get(usize::from(foe.plan))?;
        let mut intent = Intent::default();
        for e in &m.effects {
            match e {
                Effect::Hit { n, times, .. } => {
                    let n = self.blow(n.base, &foe.body, &self.you);
                    intent.hit = Some((n, times.base));
                }
                Effect::Guard { .. } => intent.guard = true,
                Effect::Give { to: To::Target, .. } | Effect::Pearls { .. } => intent.bad = true,
                Effect::Give { .. } | Effect::Heal { .. } | Effect::Double { .. } => {
                    intent.good = true;
                }
                Effect::Add { .. } => intent.junk = true,
                Effect::Call { .. } => intent.call = true,
                _ => {}
            }
        }
        Some(intent)
    }
    /// Damage on the way to you this turn, before your guard.
    pub fn threat(&self) -> i16 {
        let hits = self.fight.foes.iter().filter_map(|f| self.intent(f)?.hit);
        hits.map(|(n, times)| n * times).sum()
    }

    // ── Your turn ───────────────────────────────────────────────
    fn start_turn(&mut self, log: &mut impl Log) {
        let turn = self.fight.turn;
        log.note(|| Event::Turn { turn });
        self.fight.played = 0;
        self.fight.attacks = 0;
        for t in &mut self.fight.tallies {
            t.done = false;
        }
        for k in self.fight.keeps.iter_mut() {
            k.done = false;
        }
        if self.you.has(Status::Anchored) == 0 {
            self.you.guard = 0;
        }
        self.phase = Phase::Turn;
        self.fight.air = self.lib.air + self.perk(|p| p.air.into()) as i8;
        self.fester(0, log);
        let n = self.pressure(turn);
        if n > 0 && !self.settled(log) {
            log.note(|| Event::Pressure);
            self.lose(0, n, None, log);
        }
        if self.settled(log) {
            return;
        }
        self.draw(i16::from(self.lib.draw) + self.perk(|p| p.draw.into()), log);
        self.trigger(When::Turn, log);
        self.settled(log);
    }
    /// The health it costs to still be here on that turn. No guard helps.
    pub fn pressure(&self, turn: u8) -> i16 {
        2 * i16::from(turn.saturating_sub(CALM))
    }
    pub fn cost(&self, h: &Held) -> i8 {
        let face = &self.lib.card(h.def).faces[usize::from(h.sharp)];
        if face.marks.contains(Marks::DEEP) {
            self.fight.air
        } else if h.free {
            0
        } else {
            face.cost
        }
    }
    pub fn playable(&self, h: &Held) -> bool {
        let face = &self.lib.card(h.def).faces[usize::from(h.sharp)];
        let time = self.fight.played < FLURRY;
        time && !face.marks.contains(Marks::STUCK) && self.cost(h) <= self.fight.air
    }
    pub(super) fn plays(&self, out: &mut Vec<Action>) {
        for (i, h) in self.fight.hand.iter().enumerate() {
            if !self.playable(h) {
                continue;
            }
            let card = i as u8;
            if self.lib.card(h.def).faces[usize::from(h.sharp)].aimed() {
                let foes = 0..self.fight.foes.len();
                out.extend(foes.map(|at| Action::Play { card, at: at as u8 }));
            } else {
                out.push(Action::Play { card, at: NONE });
            }
        }
        out.push(Action::End);
    }

    pub(super) fn play(&mut self, card: u8, at: u8, log: &mut impl Log) {
        let cost = self.cost(&self.fight.hand[usize::from(card)]);
        let mut held = self.fight.hand.remove(card.into());
        self.fight.air -= cost;
        log.note(|| Event::Play {
            card: held.def,
            id: held.id,
            at,
        });
        let def = self.lib.card(held.def);
        let face = &def.faces[usize::from(held.sharp)];
        let target = self.fight.foes.get(usize::from(at)).map(|f| f.id);
        let mut again = 1;
        if def.kind == Kind::Attack && self.you.has(Status::Echo) > 0 {
            self.you.change(Status::Echo, -1);
            again = 2;
        }
        let mut pick = None;
        for _ in 0..again {
            let mut act = Act {
                target,
                card: Some(held),
                air: cost.into(),
                ..Act::default()
            };
            self.run(&face.effects, &mut act, log);
            held = act.card.unwrap_or(held);
            pick = act.pick.or(pick);
            if self.fight.foes.is_empty() || self.you.health <= 0 {
                break;
            }
        }
        held.free = false;
        held.plays = held.plays.saturating_add(1);
        self.fight.played = self.fight.played.saturating_add(1);
        if def.kind == Kind::Attack {
            self.fight.attacks = self.fight.attacks.saturating_add(1);
        }
        if def.kind == Kind::Power {
            self.keep(held, log);
        } else if face.marks.contains(Marks::SINKS) {
            self.sink(held, log);
        } else {
            self.fight.discard.push(held);
        }
        let moment = match def.kind {
            Kind::Attack => When::Attack,
            Kind::Skill | Kind::Junk => When::Skill,
            Kind::Power => When::Power,
        };
        self.trigger(moment, log);
        self.trigger(When::Card, log);
        if self.settled(log) {
            return;
        }
        if let Some((what, n)) = pick {
            self.demand(what, n, log);
        }
    }
    /// Where a card certainly leads, before it is played. Whatever hangs on dice,
    /// on the next cards or on other cards at work is left out.
    pub fn forecast(&self, card: u8, at: u8) -> Self {
        let mut run = *self;
        run.fight.nested = u8::MAX;
        let held = run.fight.hand.remove(card.into());
        let cost = self.cost(&held);
        let def = self.lib.card(held.def);
        let twice = def.kind == Kind::Attack && self.you.has(Status::Echo) > 0;
        let one = self.fight.foes.len() == 1;
        let mut act = Act {
            target: self.fight.foes.get(usize::from(at)).map(|f| f.id),
            card: Some(held),
            air: cost.into(),
            ..Act::default()
        };
        for _ in 0..1 + u8::from(twice) {
            for e in &def.faces[usize::from(held.sharp)].effects {
                let dice = |to: To| to == To::Random && !one;
                let sure = match e {
                    Effect::Hit { to, .. } | Effect::Give { to, .. } => !dice(*to),
                    Effect::Draw { .. } | Effect::Add { .. } | Effect::Pick { .. } => false,
                    _ => true,
                };
                if sure && run.you.health > 0 && !run.fight.foes.is_empty() {
                    run.effect(e, &mut act, &mut ());
                }
            }
        }
        run
    }
    /// Damage of each hit and how many, for a card whose text only says how to
    /// count them.
    pub fn tally(&self, held: &Held) -> Option<(i16, i16)> {
        let face = &self.lib.card(held.def).faces[usize::from(held.sharp)];
        let act = Act {
            card: Some(*held),
            air: self.cost(held).into(),
            ..Act::default()
        };
        face.effects.iter().find_map(|e| {
            let Effect::Hit { n, times, .. } = e else {
                return None;
            };
            let per = n.per.or(times.per).filter(|&per| per != Count::Venom)?;
            // It does not count itself.
            let own = i16::from(per == Count::Hand);
            let hits = self.amount(*times, &act) - own * times.by;
            let base = self.amount(*n, &act) - own * n.by + i16::from(held.grown);
            Some((self.blow(base, &self.you, &Body::default()), hits.max(0)))
        })
    }
    fn keep(&mut self, held: Held, log: &mut impl Log) {
        let item = Item {
            def: held.def,
            sharp: held.sharp,
        };
        if self.face(item).keeps.is_empty() {
            return;
        }
        log.note(|| Event::Keep { card: held.def });
        match self.fight.keeps.iter_mut().find(|k| k.item == item) {
            Some(k) => k.n = k.n.saturating_add(1),
            None => {
                self.fight.keeps.push(Keep {
                    item,
                    n: 1,
                    ..Keep::default()
                });
            }
        }
    }

    pub fn pickable(&self, what: Pick, i: usize) -> bool {
        let h = &self.fight.hand[i];
        let junk = self.lib.card(h.def).kind == Kind::Junk;
        match what {
            Pick::Sharpen => !h.sharp && !junk,
            Pick::Free => !junk && !h.free,
            _ => true,
        }
    }
    /// Ask for cards from the hand, unless there is no choice.
    fn demand(&mut self, what: Pick, n: i16, log: &mut impl Log) {
        let fits = |run: &Self| {
            let hand = 0..run.fight.hand.len();
            hand.filter(|&i| run.pickable(what, i)).count() as i16
        };
        if fits(self) > n {
            self.phase = Phase::Pick(what, n as u8);
            return;
        }
        for i in (0..self.fight.hand.len()).rev() {
            if self.pickable(what, i) {
                self.handle(what, i, log);
            }
        }
        self.phase = Phase::Turn;
        self.settled(log);
    }
    pub(super) fn pick(&mut self, what: Pick, n: u8, i: u8, log: &mut impl Log) {
        self.handle(what, i.into(), log);
        self.phase = Phase::Turn;
        if !self.settled(log) && n > 1 {
            self.demand(what, i16::from(n) - 1, log);
        }
    }
    fn handle(&mut self, what: Pick, i: usize, log: &mut impl Log) {
        let id = self.fight.hand[i].id;
        match what {
            Pick::Sink => {
                let held = self.fight.hand.remove(i);
                self.sink(held, log);
            }
            Pick::Discard => {
                let held = self.fight.hand.remove(i);
                self.fight.discard.push(held);
                log.note(|| Event::Discard { id });
            }
            Pick::Tuck => {
                let held = self.fight.hand.remove(i);
                self.fight.draw.push(held);
                log.note(|| Event::Tuck { id });
            }
            Pick::Sharpen => {
                self.fight.hand[i].sharp = true;
                log.note(|| Event::Sharpen { id });
            }
            Pick::Copy => {
                let held = self.fight.hand[i];
                self.add(held, Pile::Hand, log);
            }
            Pick::Free => self.fight.hand[i].free = true,
        }
    }
    fn sink(&mut self, held: Held, log: &mut impl Log) {
        self.fight.sunk.push(held);
        log.note(|| Event::Sink {
            id: held.id,
            card: held.def,
        });
        self.trigger(When::Sink, log);
    }
    fn add(&mut self, like: Held, to: Pile, log: &mut impl Log) {
        let id = self.id();
        let held = Held { id, ..like };
        let to = if to == Pile::Hand && self.fight.hand.full() {
            Pile::Discard
        } else {
            to
        };
        match to {
            Pile::Hand => self.fight.hand.push(held),
            Pile::Discard => self.fight.discard.push(held),
            Pile::Draw => {
                let at = self.dice.random_range(0..=self.fight.draw.len());
                self.fight.draw.insert(at, held)
            }
        };
        log.note(|| Event::Added {
            id,
            card: held.def,
            to,
        });
    }
    fn draw(&mut self, n: i16, log: &mut impl Log) {
        for _ in 0..n {
            if self.fight.hand.full() {
                return;
            }
            if self.fight.draw.is_empty() {
                if self.fight.discard.is_empty() {
                    return;
                }
                std::mem::swap(&mut self.fight.draw, &mut self.fight.discard);
                self.fight.draw.shuffle(&mut self.dice);
                log.note(|| Event::Shuffle);
                self.trigger(When::Shuffle, log);
            }
            if let Some(held) = self.fight.draw.pop() {
                self.fight.hand.push(held);
                log.note(|| Event::Drawn { id: held.id });
            }
        }
    }

    // ── The creatures' turn ─────────────────────────────────────
    pub(super) fn end_turn(&mut self, log: &mut impl Log) {
        self.trigger(When::End, log);
        // Some junk does something while it is still in your hand.
        for i in 0..self.fight.hand.len() {
            let h = self.fight.hand[i];
            for t in &self.lib.card(h.def).faces[usize::from(h.sharp)].keeps {
                if self.lib.card(h.def).kind == Kind::Junk && t.when == When::End {
                    self.run(&t.effects, &mut Act::default(), log);
                }
            }
        }
        self.harden(0, log);
        if self.settled(log) {
            return;
        }
        for i in (0..self.fight.hand.len()).rev() {
            let h = self.fight.hand[i];
            let marks = self.lib.card(h.def).faces[usize::from(h.sharp)].marks;
            if marks.contains(Marks::STAYS) {
                self.fight.hand[i].free = false;
                continue;
            }
            let mut held = self.fight.hand.remove(i);
            held.free = false;
            if marks.contains(Marks::DRIFTS) {
                self.sink(held, log);
            } else {
                self.fight.discard.push(held);
            }
        }
        self.you.set(Status::Rush, 0);
        let had = self.you.status;
        let ids: List<u8, FOES> = {
            let mut ids = List::default();
            for f in self.fight.foes.iter() {
                ids.push(f.id);
            }
            ids
        };
        for &id in ids.iter() {
            self.act(id, log);
            if self.settled(log) {
                return;
            }
        }
        // What was on you before they acted wears off, what they just did stays.
        for s in [Status::Exposed, Status::Weary, Status::Leaky] {
            if had[s as usize] > 0 {
                self.you.change(s, -1);
            }
            for f in self.fight.foes.iter_mut() {
                f.body.change(s, -1);
            }
        }
        self.round(log);
    }
    fn act(&mut self, id: u8, log: &mut impl Log) {
        let Some(i) = self.spot(id) else { return };
        let body = &mut self.fight.foes[i].body;
        if body.has(Status::Anchored) == 0 {
            body.guard = 0;
        }
        self.fester(id, log);
        let Some(i) = self.spot(id) else { return };
        let foe = &mut self.fight.foes[i];
        let plan = foe.plan;
        let moves = &self.lib.foe(foe.def).moves;
        let Some(m) = moves.get(usize::from(plan)) else {
            return;
        };
        foe.used |= 1 << plan;
        // One more, because the next round begins by taking one away.
        foe.rests[usize::from(plan)] = if m.rest > 0 { m.rest + 1 } else { 0 };
        log.note(|| Event::Act { on: id, plan });
        let mut act = Act {
            from: id,
            target: Some(0),
            ..Act::default()
        };
        self.run(&m.effects, &mut act, log);
        self.harden(id, log);
    }

    // ── Effects ─────────────────────────────────────────────────
    pub fn spot(&self, id: u8) -> Option<usize> {
        self.fight.foes.iter().position(|f| f.id == id)
    }
    fn body(&mut self, id: u8) -> Option<&mut Body> {
        if id == 0 {
            return Some(&mut self.you);
        }
        let i = self.spot(id)?;
        Some(&mut self.fight.foes[i].body)
    }
    fn peek(&self, id: u8) -> Option<&Body> {
        if id == 0 {
            return Some(&self.you);
        }
        Some(&self.fight.foes[self.spot(id)?].body)
    }

    /// Damage of one hit, before guard.
    pub fn blow(&self, base: i16, from: &Body, to: &Body) -> i16 {
        let mut n = i32::from(base + from.has(Status::Might) + from.has(Status::Rush)).max(0) * 4;
        if from.has(Status::Weary) > 0 {
            n = n * 3 / 4;
        }
        if to.has(Status::Exposed) > 0 {
            n = n * 3 / 2;
        }
        (n / 4).min(999) as i16
    }
    pub fn cover(&self, base: i16, who: &Body) -> i16 {
        let n = (base + who.has(Status::Grip)).max(0);
        if who.has(Status::Leaky) > 0 {
            n * 3 / 4
        } else {
            n
        }
    }

    pub fn count(&self, what: Count, target: Option<u8>, held: Option<&Held>, air: i16) -> i16 {
        match what {
            Count::Guard => self.you.guard,
            Count::Hand => self.fight.hand.len() as i16,
            Count::Sunk => self.fight.sunk.len() as i16,
            Count::Attacks => self.fight.attacks.into(),
            Count::Cards => self.fight.played.into(),
            Count::Might => self.you.has(Status::Might) + self.you.has(Status::Rush),
            Count::Venom => (target.and_then(|t| self.peek(t))).map_or(0, |b| b.has(Status::Venom)),
            Count::Foes => self.fight.foes.len() as i16,
            Count::Junk => {
                let junk = |h: &&Held| self.lib.card(h.def).kind == Kind::Junk;
                self.fight.hand.iter().filter(junk).count() as i16
            }
            Count::Air => air,
            Count::Plays => held.map_or(0, |h| h.plays.into()),
        }
    }
    fn amount(&self, a: Amount, act: &Act) -> i16 {
        let count = |per| self.count(per, act.target, act.card.as_ref(), act.air);
        a.base + a.per.map_or(0, |per| a.by * count(per))
    }
    fn test(&self, test: If, act: &Act) -> bool {
        match test {
            If::Kill => act.killed,
            If::Has(s) => act
                .target
                .and_then(|t| self.peek(t))
                .is_some_and(|b| b.has(s) > 0),
            If::Threat => {
                let foe = act.target.and_then(|t| self.spot(t));
                let intent = foe.and_then(|i| self.intent(&self.fight.foes[i]));
                intent.is_some_and(|i| i.hit.is_some())
            }
            If::Empty => self.fight.hand.is_empty(),
            If::Played(n) => i16::from(self.fight.played) >= n,
            If::Sunk(n) => self.fight.sunk.len() as i16 >= n,
            If::Bare => self.you.guard == 0,
        }
    }
    /// Everyone an effect reaches, by id.
    fn reach(&mut self, to: To, act: &Act) -> List<u8, FOES> {
        let mut all = List::default();
        match to {
            To::Target => {
                if let Some(t) = act.target {
                    all.push(t);
                }
            }
            To::You => {
                all.push(act.from);
            }
            To::All => {
                for f in self.fight.foes.iter() {
                    all.push(f.id);
                }
            }
            To::Random => {
                if !self.fight.foes.is_empty() {
                    let i = self.dice.random_range(0..self.fight.foes.len());
                    all.push(self.fight.foes[i].id);
                }
            }
        }
        all
    }

    fn run(&mut self, effects: &[Effect], act: &mut Act, log: &mut impl Log) {
        for e in effects {
            if self.you.health <= 0 || self.fight.foes.is_empty() {
                return;
            }
            self.effect(e, act, log);
        }
    }
    fn effect(&mut self, e: &Effect, act: &mut Act, log: &mut impl Log) {
        match *e {
            Effect::Hit { n, times, to, sap } => {
                let grown = act.card.map_or(0, |h| h.grown.into());
                let n = self.amount(n, act) + grown;
                for _ in 0..self.amount(times, act) {
                    for &id in self.reach(to, act).iter() {
                        self.hit(n, id, sap, act, log);
                    }
                    if self.you.health <= 0 {
                        return;
                    }
                }
            }
            Effect::Guard { n } => {
                let n = self.amount(n, act);
                let moved = act.card.is_some() || act.from != 0;
                self.guard(act.from, n, moved, log);
            }
            Effect::Give { status, n, to } => {
                let n = self.amount(n, act);
                for &id in self.reach(to, act).iter() {
                    self.give(id, status, n, log);
                }
            }
            Effect::Draw { n } => self.draw(self.amount(n, act), log),
            Effect::Air { n } => {
                let n = self.amount(n, act);
                self.fight.air = (self.fight.air + n as i8).max(0);
                log.note(|| Event::Air { n });
            }
            Effect::Heal { n } if act.from == 0 => self.heal(n, log),
            Effect::Heal { n } => self.nurse(act.from, n, log),
            Effect::Hurt { n } => self.lose(0, n, None, log),
            Effect::Add { n, to, def, .. } => {
                let like = Held {
                    def,
                    ..Held::default()
                };
                for _ in 0..n {
                    self.add(like, to, log);
                }
            }
            Effect::Pick { what, n } => act.pick = Some((what, n)),
            Effect::Every { what, junk } => {
                for i in (0..self.fight.hand.len()).rev() {
                    let is_junk = self.lib.card(self.fight.hand[i].def).kind == Kind::Junk;
                    if self.pickable(what, i) && (is_junk || !junk) {
                        self.handle(what, i, log);
                    }
                }
            }
            Effect::Double { status, to } => {
                for &id in self.reach(to, act).iter() {
                    let n = self.peek(id).map_or(0, |b| b.has(status));
                    self.give(id, status, n, log);
                }
            }
            Effect::DoubleGuard => {
                let n = self.you.guard;
                self.guard(act.from, n, false, log);
            }
            Effect::Grow { n } => {
                if let Some(h) = &mut act.card {
                    h.grown = h.grown.saturating_add(n as i8);
                }
            }
            Effect::When { test, ref then } => {
                if self.test(test, act) {
                    self.run(then, act, log);
                }
            }
            Effect::Call { def, .. } => {
                let mut dice = self.dice;
                if let Some(on) = self.join(def, &mut dice) {
                    log.note(|| Event::Join { on });
                }
                self.dice = dice;
            }
            Effect::Pearls { n } => self.pay(n, log),
            Effect::Grown { n } => self.grow(n, log),
        }
    }

    fn hit(&mut self, n: i16, id: u8, sap: bool, act: &mut Act, log: &mut impl Log) {
        // What powers and finds do by themselves is not a blow of yours.
        let blow = act.card.is_some() || act.from != 0;
        let (Some(&from), Some(&to)) = (self.peek(act.from), self.peek(id)) else {
            return;
        };
        if to.health <= 0 {
            return;
        }
        let n = if blow { self.blow(n, &from, &to) } else { n };
        let Some(body) = self.body(id) else { return };
        if body.has(Status::Slips) > 0 {
            body.change(Status::Slips, -1);
            log.note(|| Event::Slip { on: id });
            return;
        }
        let kept = n.min(body.guard);
        body.guard -= kept;
        let lost = n - kept;
        log.note(|| Event::Hit {
            from: act.from,
            on: id,
            lost,
            kept,
        });
        if lost > 0 {
            self.wound(id, lost, log);
            if let Some(body) = self.body(id)
                && body.has(Status::Crust) > 0
            {
                body.change(Status::Crust, -1);
            }
            if sap && act.from == 0 {
                self.heal(lost, log);
            } else if sap {
                self.nurse(act.from, lost, log);
            }
        }
        if blow && to.has(Status::Spines) > 0 {
            let n = to.has(Status::Spines);
            let Some(body) = self.body(act.from) else {
                return;
            };
            let kept = n.min(body.guard);
            body.guard -= kept;
            self.lose(act.from, n - kept, Some(Status::Spines), log);
        }
        act.killed |= self.sweep(log);
    }
    /// Health gone, whatever the guard.
    fn lose(&mut self, id: u8, n: i16, status: Option<Status>, log: &mut impl Log) {
        if n <= 0 {
            return;
        }
        log.note(|| Event::Ache {
            on: id,
            lost: n,
            status,
        });
        self.wound(id, n, log);
        self.sweep(log);
    }
    fn wound(&mut self, id: u8, n: i16, log: &mut impl Log) {
        let Some(body) = self.body(id) else { return };
        body.health -= n;
        if id != 0 {
            return;
        }
        if self.you.health <= 0 && !self.rescued {
            let share = self.perk(|p| p.lifebuoy);
            if share > 0 {
                self.rescued = true;
                self.you.health = (self.you.limit * share / 100).max(1);
                let n = self.you.health;
                log.note(|| Event::Rescue { n });
            }
        }
        if self.you.health > 0 {
            self.trigger(When::Hurt, log);
        }
    }
    /// Take away who has fallen. Answers whether anyone has.
    fn sweep(&mut self, log: &mut impl Log) -> bool {
        let mut any = false;
        while let Some(i) = self.fight.foes.iter().position(|f| f.body.health <= 0) {
            let foe = self.fight.foes.remove(i);
            log.note(|| Event::Fall { on: foe.id });
            any = true;
            self.trigger(When::Kill, log);
        }
        any
    }
    fn guard(&mut self, id: u8, n: i16, moved: bool, log: &mut impl Log) {
        let Some(&body) = self.peek(id) else { return };
        let n = if moved { self.cover(n, &body) } else { n };
        if n <= 0 {
            return;
        }
        if let Some(body) = self.body(id) {
            body.guard = (body.guard + n).min(GUARD_CAP);
        }
        log.note(|| Event::Guard { on: id, n });
    }
    fn give(&mut self, id: u8, status: Status, n: i16, log: &mut impl Log) {
        if n == 0 {
            return;
        }
        if let Some(body) = self.body(id) {
            body.change(status, n);
            log.note(|| Event::Status { on: id, status, n });
        }
    }
    fn nurse(&mut self, id: u8, n: i16, log: &mut impl Log) {
        let Some(body) = self.body(id) else { return };
        let n = n.min(body.limit - body.health);
        if n > 0 {
            body.health += n;
            log.note(|| Event::Heal { on: id, n });
        }
    }
    pub(super) fn fester(&mut self, id: u8, log: &mut impl Log) {
        let n = self.peek(id).map_or(0, |b| b.has(Status::Venom));
        if n > 0 {
            if let Some(body) = self.body(id) {
                body.change(Status::Venom, -1);
            }
            self.lose(id, n, Some(Status::Venom), log);
        }
    }
    fn harden(&mut self, id: u8, log: &mut impl Log) {
        let n = self.peek(id).map_or(0, |b| b.has(Status::Crust));
        self.guard(id, n, false, log);
    }

    /// Whether the fight has ended, and what follows.
    fn settled(&mut self, log: &mut impl Log) -> bool {
        if !self.fighting() && !matches!(self.phase, Phase::Map) {
            return true;
        }
        if self.you.health <= 0 {
            self.you.health = 0;
            self.phase = Phase::Lost;
            return true;
        }
        if self.fight.foes.is_empty() {
            self.victory(log);
            return true;
        }
        false
    }

    /// Powers and finds that wait for this moment.
    pub(super) fn trigger(&mut self, when: When, log: &mut impl Log) {
        // Sinking may draw, and drawing may shuffle, but not for ever.
        if self.fight.nested >= 4 {
            return;
        }
        self.fight.nested += 1;
        let turn = self.fight.turn;
        let due = |t: &Trigger, tally: &mut Tally| {
            if t.when != when || t.turn != 0 && t.turn != turn || t.first && tally.done {
                return false;
            }
            tally.done = true;
            tally.count += 1;
            if t.every > 1 && tally.count < t.every {
                return false;
            }
            tally.count = 0;
            true
        };
        for i in 0..self.finds.len() {
            let find = self.finds[i];
            for t in &self.lib.find(find).keeps {
                if due(t, &mut self.fight.tallies[i]) {
                    log.note(|| Event::Stir { find });
                    self.moment(t, log);
                }
            }
        }
        for i in 0..self.fight.keeps.len() {
            let keep = self.fight.keeps[i];
            for t in &self.face(keep.item).keeps {
                let mut tally = Tally {
                    count: keep.count,
                    done: keep.done,
                };
                let now = due(t, &mut tally);
                let k = &mut self.fight.keeps[i];
                (k.count, k.done) = (tally.count, tally.done);
                if now {
                    log.note(|| Event::Power {
                        card: keep.item.def,
                    });
                    for _ in 0..keep.n {
                        self.moment(t, log);
                    }
                }
            }
        }
        self.fight.nested -= 1;
    }
    fn moment(&mut self, t: &Trigger, log: &mut impl Log) {
        // Winning pays out after the last enemy has gone.
        if t.when == When::Won {
            for e in &t.effects {
                match *e {
                    Effect::Heal { n } => self.heal(n, log),
                    Effect::Pearls { n } => self.pay(n, log),
                    Effect::Grown { n } => self.grow(n, log),
                    _ => {}
                }
            }
            return;
        }
        self.run(&t.effects, &mut Act::default(), log);
    }
}
