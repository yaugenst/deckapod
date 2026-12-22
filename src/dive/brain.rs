//! How the computer plays, on both sides. Rules of thumb read the same card
//! definitions as the rules, so a new card needs no advice of its own.
//!
//! The crab plans with the shared search. For the diver, `weigh` compares choices
//! by playing on from each of them, which got further than the search did.
use super::*;
use crate::search::{self, Game, Search, Settings};
use rand::rngs::StdRng;

/// How the computer searches a fight, unless told otherwise.
pub fn settings() -> Settings {
    Settings {
        explore: 0.6,
        horizon: 10,
        focus: 1.,
    }
}

/// The crab's plan for the creature whose turn it is to get one.
pub fn plan(run: &Dive, iterations: usize, seed: u64) -> Action {
    let mut actions = vec![];
    run.options(&mut actions);
    if actions.len() > 1 {
        let mut search = Search::new(Bout(*run), CRAB, seed, settings());
        search.run(iterations);
        if let Some(best) = search.best() {
            return best;
        }
    }
    actions[0]
}

/// One fight of a run. It ends when the fight does.
#[derive(Clone, Copy, Debug)]
pub struct Bout(pub Dive);

pub const DIVER: usize = 0;
pub const CRAB: usize = 1;

fn look(h: &Held) -> u64 {
    u64::from(h.def) << 24
        | u64::from(h.grown as u8) << 8
        | u64::from(h.free) << 1
        | u64::from(h.sharp)
}

/// What a player could tell apart. Copies of a card are the same move.
fn key(run: &Dive, action: Action) -> u64 {
    let hand = |i: u8| look(&run.fight.hand[usize::from(i)]);
    let (tag, rest) = match action {
        Action::Play { card, at } => {
            let foe = run.fight.foes.get(usize::from(at)).map_or(0, |f| f.id);
            (1, hand(card) << 8 | u64::from(foe))
        }
        Action::Pick(i) => (2, hand(i)),
        Action::Plan(m) => {
            let Phase::Plan(i) = run.phase else {
                return u64::MAX;
            };
            (3, u64::from(i) << 8 | u64::from(m))
        }
        Action::End => (4, 0),
        Action::Go(i) => (5, i.into()),
        Action::Take(i) => (6, i.into()),
        Action::Skip => (7, 0),
        Action::Rest => (8, 0),
        Action::Card(i) => {
            let item = run.deck[usize::from(i)];
            (9, u64::from(item.def) << 1 | u64::from(item.sharp))
        }
        Action::Buy(i) => (10, i.into()),
        Action::Leave => (11, 0),
        Action::Choose(i) => (12, i.into()),
    };
    rest << 4 | tag
}

impl Dive {
    /// Every move once, however many copies of a card it could use.
    pub fn options(&self, out: &mut Vec<Action>) {
        self.actions(out);
        let mut seen: List<u64, 128> = List::default();
        out.retain(|&a| {
            let k = key(self, a);
            !seen.contains(&k) && seen.push(k)
        });
    }
    pub fn key(&self, action: Action) -> u64 {
        key(self, action)
    }

    /// Health the other side still has, counting what venom will do.
    fn toughness(&self) -> f32 {
        let one = |f: &Foe| {
            let venom = f32::from(f.body.has(Status::Venom));
            let rot = venom * (venom + 1.) / 2.;
            let shell = f32::from(f.body.guard) * 0.6 + f32::from(f.body.has(Status::Crust)) * 2.5;
            (f32::from(f.body.health) - rot * 0.8).max(1.)
                + shell
                + f32::from(f.body.has(Status::Slips)) * 8.
        };
        self.fight.foes.iter().map(one).sum()
    }
    /// Turns this fight is likely to go on.
    fn ahead(&self) -> f32 {
        let pace = 14. + 9. * f32::from(self.depth) + f32::from(self.you.has(Status::Might)) * 3.;
        (self.toughness() / pace).clamp(0.5, 9.)
    }
    /// Health you are likely to have when it is over.
    fn left(&self) -> f32 {
        let depth = f32::from(self.depth);
        let menace: f32 = (self.fight.foes.iter())
            .map(|f| {
                let share = 7. + 4.5 * depth + f32::from(f.body.has(Status::Might)) * 1.4;
                let size = (f32::from(f.body.limit) / (34. + 22. * depth)).clamp(0.5, 1.8);
                share * size
            })
            .sum();
        let cover = 6.
            + 3.5 * depth
            + f32::from(self.you.has(Status::Grip)) * 2.
            + f32::from(self.you.has(Status::Crust));
        let turns = self.ahead();
        let venom = f32::from(self.you.has(Status::Venom));
        f32::from(self.you.health)
            - (menace - cover).max(menace * 0.25) * turns * 0.75
            - venom * (venom + 1.) / 2.
    }

    /// How well the run is going, from 0 (lost) to 1 (won).
    pub fn outlook(&self) -> f32 {
        match self.phase {
            Phase::Lost => return 0.,
            Phase::Won => return 1.,
            _ => {}
        }
        let last = self.depth + 1 == DEPTHS && self.fight.rank == Rank::Guardian;
        if !self.fighting() {
            return self.standing(f32::from(self.you.health));
        }
        let left = self.left();
        let risk = 1. / (1. + (-left / 7.).exp());
        if last {
            return risk;
        }
        risk * self.standing(left.max(1.))
    }
    fn standing(&self, health: f32) -> f32 {
        let share = (health / f32::from(self.you.limit)).clamp(0., 1.);
        let extra = f32::from(self.you.limit - self.lib.health) * 0.002
            + f32::from(self.pearls).min(300.) * 0.0004;
        (0.3 + 0.6 * share.powf(0.7) + extra).clamp(0.02, 0.98)
    }

    // ── What a card is good for ─────────────────────────────────
    /// Worth of effects right now, in points of damage.
    fn appeal(&self, effects: &[Effect], held: Option<&Held>, at: Option<u8>, air: i16) -> f32 {
        let mut sum = 0.;
        let ahead = self.ahead();
        let amount = |a: Amount| {
            let count = |per| self.count(per, at, held, air);
            a.base + a.per.map_or(0, |per| a.by * count(per))
        };
        let foes = || self.fight.foes.iter();
        for e in effects {
            sum += match *e {
                Effect::Hit { n, times, to, sap } => {
                    let n = amount(n) + held.map_or(0, |h| h.grown.into());
                    let times = amount(times);
                    let one = |f: &Foe| {
                        let blow = if held.is_some() {
                            self.blow(n, &self.you, &f.body)
                        } else {
                            n
                        };
                        let slips = f.body.has(Status::Slips).min(times);
                        let total = blow * (times - slips);
                        let through = (total - f.body.guard).clamp(0, f.body.health);
                        let mut worth = f32::from(through)
                            + f32::from(total.min(f.body.guard)) * 0.35
                            + f32::from(slips) * 5.;
                        if through >= f.body.health {
                            // One less to worry about.
                            let hits = self.intent(f).and_then(|i| i.hit);
                            worth += 6. + hits.map_or(3., |(n, t)| f32::from(n * t));
                        }
                        worth -= f32::from(f.body.has(Status::Spines) * times) * 0.8;
                        if sap {
                            let hurt = self.you.limit - self.you.health;
                            worth += f32::from(through.min(hurt)) * 0.9;
                        }
                        worth
                    };
                    match to {
                        To::All => foes().map(one).sum(),
                        To::Random => {
                            let all = self.fight.foes.len().max(1) as f32;
                            foes().map(one).sum::<f32>() / all
                        }
                        _ => foes().filter(|f| Some(f.id) == at).map(one).sum(),
                    }
                }
                Effect::Guard { n } => {
                    let n = if held.is_some() {
                        self.cover(amount(n), &self.you)
                    } else {
                        amount(n)
                    };
                    self.shelter(n)
                }
                Effect::DoubleGuard => self.shelter(self.you.guard),
                Effect::Give { status, n, to } => self.imprint(status, amount(n), to, at, ahead),
                Effect::Double { status, to } => {
                    let n = match to {
                        To::You => self.you.has(status),
                        _ => (at.and_then(|t| self.spot(t)))
                            .map_or(0, |i| self.fight.foes[i].body.has(status)),
                    };
                    self.imprint(status, n, to, at, ahead)
                }
                Effect::Draw { n } => {
                    let room = HAND - self.fight.hand.len();
                    f32::from(amount(n).min(room as i16)) * (2.2 + f32::from(self.fight.air))
                }
                Effect::Air { n } => {
                    let stuck = self
                        .fight
                        .hand
                        .iter()
                        .any(|h| self.cost(h) > self.fight.air);
                    f32::from(amount(n)) * if stuck || held.is_none() { 6. } else { 1. }
                }
                Effect::Heal { n } => f32::from(n) * 0.8,
                Effect::Hurt { n } => {
                    let thin = self.you.health - n < 12;
                    -f32::from(n) * if thin { 4. } else { 0.9 }
                }
                Effect::Add { n, .. } => -2.5 * f32::from(n),
                Effect::Pick { what, n } => match what {
                    Pick::Sink => 1.5,
                    Pick::Discard => -1.5 * f32::from(n),
                    Pick::Tuck => -0.5,
                    Pick::Sharpen => 3.,
                    Pick::Copy => 6.,
                    Pick::Free => 5.,
                },
                Effect::Every { what, junk } => {
                    let hand = self.fight.hand.len() as f32;
                    match what {
                        Pick::Sink if junk => {
                            f32::from(self.count(Count::Junk, None, None, 0)) * 3.
                        }
                        Pick::Sink => -2.5 * hand,
                        Pick::Sharpen => 2.5 * hand,
                        Pick::Free => {
                            let cost = |h: &Held| f32::from(self.cost(h).max(0));
                            let all: f32 = self.fight.hand.iter().map(cost).sum();
                            (all - f32::from(self.fight.air)).max(0.) * 6.
                        }
                        _ => 0.,
                    }
                }
                Effect::Grow { n } => f32::from(n) * (ahead / 3.).min(1.5),
                Effect::When { test, ref then } => {
                    let sure = match test {
                        If::Has(s) => (at.and_then(|t| self.spot(t)))
                            .is_some_and(|i| self.fight.foes[i].body.has(s) > 0),
                        If::Threat => (at.and_then(|t| self.spot(t)))
                            .and_then(|i| self.intent(&self.fight.foes[i]))
                            .is_some_and(|i| i.hit.is_some()),
                        If::Bare => self.you.guard == 0,
                        _ => false,
                    };
                    let chance = match test {
                        // It pays to land the last blow with it.
                        If::Kill => 0.5,
                        _ if sure => 1.,
                        _ => 0.,
                    };
                    chance * self.appeal(then, held, at, air)
                }
                Effect::Pearls { n } => f32::from(n) * 0.3,
                Effect::Grown { n } => f32::from(n) * 4.,
                Effect::Call { .. } => 0.,
            };
        }
        sum
    }
    /// Guard is worth most against a blow that is already on its way.
    fn shelter(&self, n: i16) -> f32 {
        let open = (self.threat() - self.you.guard).max(0);
        let caught = n.min(open);
        let pressing = if open >= self.you.health { 3. } else { 1.15 };
        let keeps = if self.you.has(Status::Anchored) > 0 {
            0.6
        } else {
            0.08
        };
        f32::from(caught) * pressing + f32::from(n - caught) * keeps
    }
    fn imprint(&self, status: Status, n: i16, to: To, at: Option<u8>, ahead: f32) -> f32 {
        let n = f32::from(n);
        if to == To::You {
            return match status {
                Status::Might => n * ahead * 2.2,
                Status::Rush => n * 1.8,
                Status::Grip => n * ahead * 1.6,
                Status::Spines => n * ahead * 1.3,
                Status::Crust => n * ahead * 0.85,
                Status::Slips => {
                    let hits = self.fight.foes.iter().filter_map(|f| self.intent(f)?.hit);
                    hits.map(|(n, _)| f32::from(n)).fold(0., f32::max) * n.min(2.) * 1.2
                }
                Status::Anchored => ahead * 5.,
                Status::Echo => n * 8.,
                _ => -n * 3.,
            };
        }
        let one = |f: &Foe| {
            let life = f32::from(f.body.health);
            match status {
                Status::Venom => {
                    let had = f32::from(f.body.has(Status::Venom));
                    let turns = ahead.min(had + n);
                    // Each turn it takes what is there, one less every time.
                    let gain = n * turns.max(1.) - n.min(turns) * 0.3;
                    gain.min((life - had * (had + 1.) / 2.).max(0.)) * 0.8
                }
                Status::Exposed => {
                    let new = if f.body.has(status) > 0 { 0.4 } else { 1. };
                    (3. + n * 2.2) * new * (life / 25.).min(1.)
                }
                Status::Weary => {
                    let hits = self.intent(f).and_then(|i| i.hit);
                    let now = hits.map_or(1.5, |(n, t)| f32::from(n * t) * 0.25);
                    let new = if f.body.has(status) > 0 { 0.3 } else { 1. };
                    (now + (n - 1.) * 2.) * new
                }
                _ => 0.,
            }
        };
        let foes = self.fight.foes.iter();
        match to {
            To::All => foes.map(one).sum(),
            To::Random => foes.map(one).sum::<f32>() / self.fight.foes.len().max(1) as f32,
            _ => foes.filter(|f| Some(f.id) == at).map(one).sum(),
        }
    }
    /// What a power brings over the rest of the fight.
    fn promise(&self, keeps: &[Trigger]) -> f32 {
        let ahead = self.ahead();
        let one = |t: &Trigger| {
            let times = match t.when {
                When::Turn | When::End => ahead,
                When::Attack => ahead * 1.8,
                When::Skill => ahead * 1.4,
                When::Card => ahead * 3.2,
                When::Sink => ahead * 0.7,
                When::Power | When::Shuffle | When::Hurt => ahead * 0.5,
                When::Kill => 1.,
                When::Fight | When::Won => 1.,
            } / f32::from(t.every.max(1));
            times * self.appeal(&t.effects, None, None, 0).max(1.) * 0.8
        };
        keeps.iter().map(one).sum()
    }
    /// How much a card in your hand would do now, for the air it takes.
    fn urge(&self, h: &Held, at: u8) -> f32 {
        let card = self.lib.card(h.def);
        let face = &card.faces[usize::from(h.sharp)];
        let target = self.fight.foes.get(usize::from(at)).map(|f| f.id);
        let cost = f32::from(self.cost(h));
        let mut worth = self.appeal(&face.effects, Some(h), target, self.cost(h).into());
        if card.kind == Kind::Power {
            worth += self.promise(&face.keeps);
        }
        if card.kind == Kind::Attack && self.you.has(Status::Echo) > 0 {
            worth *= 1.8;
        }
        // Drawing first shows more of what is possible.
        let order = if cost == 0. { 1.5 } else { 0. };
        worth / (cost + 0.6) * 1.1 + order
    }

    /// Log-odds of each move, from rules of thumb.
    pub fn hunch(&self, actions: &[Action], out: &mut Vec<f32>) {
        match self.phase {
            Phase::Plan(i) => {
                let foe = &self.fight.foes[usize::from(i)];
                let moves = &self.lib.foe(foe.def).moves;
                out.extend(actions.iter().map(|&a| match a {
                    Action::Plan(m) => f32::from(moves[usize::from(m)].weight).ln(),
                    _ => 0.,
                }));
            }
            Phase::Turn => {
                for &a in actions {
                    out.push(match a {
                        Action::Play { card, at } => {
                            let h = &self.fight.hand[usize::from(card)];
                            let urge = self.urge(h, at);
                            if urge <= 0.2 { -5. } else { urge * 0.35 }
                        }
                        _ => 0.,
                    });
                }
            }
            Phase::Pick(what, _) => {
                for &a in actions {
                    let Action::Pick(i) = a else { continue };
                    let h = &self.fight.hand[usize::from(i)];
                    let card = self.lib.card(h.def);
                    let worth = match card.kind {
                        Kind::Junk => -4.,
                        _ => self.taste(Item {
                            def: h.def,
                            sharp: h.sharp,
                        }),
                    };
                    out.push(match what {
                        Pick::Sink | Pick::Discard => -worth * 1.2,
                        Pick::Tuck => worth * 0.3,
                        Pick::Free => f32::from(self.cost(h)),
                        Pick::Sharpen | Pick::Copy => worth,
                    });
                }
            }
            _ => self.browse(actions, out),
        }
    }

    // ── Between fights ──────────────────────────────────────────
    /// How good a card is to own, where 0 is not worth a place in the deck.
    pub fn taste(&self, item: Item) -> f32 {
        let card = self.lib.card(item.def);
        if card.kind == Kind::Junk {
            return -3.;
        }
        let [plain, sharp] = card.worth;
        plain + if item.sharp { sharp } else { 0. }
    }
    fn browse(&self, actions: &[Action], out: &mut Vec<f32>) {
        let share = f32::from(self.you.health) / f32::from(self.you.limit);
        let deck = self.deck.len() as f32;
        // A big deck finds its good cards less often.
        let bulk = (deck - 14.).max(0.) * 0.06;
        for &a in actions {
            out.push(match (self.phase, a) {
                (Phase::Map, Action::Go(c)) => {
                    match self.map[usize::from(self.row)][usize::from(c)] {
                        Site::Fight => 0.6 + share,
                        Site::Brute => -2.2 + 4.2 * share,
                        Site::Deal => 1.2,
                        Site::Trader => 0.2 + f32::from(self.pearls.min(250)) / 90.,
                        Site::Chest => 3.,
                        _ => 1.,
                    }
                }
                (Phase::Loot, Action::Take(i)) => {
                    2. * (self.taste(self.loot[usize::from(i)]) - bulk)
                }
                (Phase::Grand, Action::Take(i)) => {
                    let perks = &self.lib.find(self.grand[usize::from(i)]).perks;
                    f32::from(perks.air) * 1.2 + f32::from(perks.health) * 0.03
                }
                (Phase::Pocket, Action::Rest) => (0.62 - share) * 14.,
                (Phase::Pocket | Phase::Deck(Term::Sharpen), Action::Card(i)) => {
                    self.lib.card(self.deck[usize::from(i)].def).worth[1] * 4.
                }
                (Phase::Deck(Term::Twin), Action::Card(i)) => {
                    self.taste(self.deck[usize::from(i)]) * 2.5
                }
                (Phase::Deck(_), Action::Card(i)) => -self.taste(self.deck[usize::from(i)]) * 2.5,
                (Phase::Trader, Action::Card(i)) => {
                    -self.taste(self.deck[usize::from(i)]) * 1.5 - 0.3
                }
                (Phase::Trader, Action::Buy(i)) => {
                    let s = &self.stock[usize::from(i)];
                    let worth = match s.ware {
                        Ware::Card(item) => self.taste(item) - bulk,
                        Ware::Find(_) => 2.2,
                    };
                    2. * worth - f32::from(s.price) / 90.
                }
                (Phase::Deal(d), Action::Choose(i)) => {
                    let offer = &self.lib.deals[usize::from(d)].offers[usize::from(i)];
                    offer.terms.iter().map(|&t| self.bargain(t)).sum::<f32>() * 1.5
                }
                (Phase::Pocket, _) => -6.,
                _ => 0.,
            });
        }
    }
    fn bargain(&self, term: Term) -> f32 {
        let health = f32::from(self.you.health);
        let missing = f32::from(self.you.limit) - health;
        match term {
            Term::Health(n) if n > 0 => f32::from(n).min(missing) * 0.07,
            Term::Health(n) => f32::from(n) * if health < 35. { 0.25 } else { 0.08 },
            Term::Limit(n) => f32::from(n) * 0.12,
            Term::Pearls(n) => f32::from(n) * 0.012,
            Term::Find => 1.8,
            Term::Card(Rarity::Rare) => 1.3,
            Term::Card(_) => 0.6,
            Term::Drop => 0.8,
            Term::Sharpen => 0.9,
            Term::Twin => 0.8,
            Term::Lucky(n) => f32::from(n) * 0.6,
            Term::Ballast(n) => f32::from(n) * -0.7,
        }
    }
}

impl Game for Bout {
    type Action = Action;
    fn actor(&self) -> Option<usize> {
        match self.0.phase {
            Phase::Plan(_) => Some(CRAB),
            Phase::Turn | Phase::Pick(..) => Some(DIVER),
            _ => None,
        }
    }
    fn actions(&self, out: &mut Vec<Action>) {
        self.0.options(out);
    }
    fn apply(&mut self, action: Action) {
        self.0.apply(action, &mut ());
    }
    fn key(&self, action: Action) -> u64 {
        key(&self.0, action)
    }
    fn redeal(&mut self, seat: usize, rng: &mut StdRng) {
        let run = &mut self.0;
        if seat == CRAB {
            // It cannot see what you are holding, only how much.
            let n = run.fight.hand.len();
            while let Some(h) = run.fight.hand.pop() {
                run.fight.draw.push(h);
            }
            run.reseed(rng.random());
            for _ in 0..n {
                if let Some(h) = run.fight.draw.pop() {
                    run.fight.hand.push(h);
                }
            }
        }
        run.reseed(rng.random());
    }
    fn instinct(&self, actions: &[Action], out: &mut Vec<f32>) {
        self.0.hunch(actions, out);
    }
    fn clock(&self) -> u32 {
        self.0.fight.turn.into()
    }
    fn scores(&self, out: &mut Vec<f32>) {
        let mine = self.0.outlook();
        out.extend([mine, 1. - mine]);
    }
}

/// Follow instinct for one decision, whatever it is.
pub fn instinct(
    run: &Dive,
    actions: &mut Vec<Action>,
    odds: &mut Vec<f32>,
    focus: f32,
    rng: &mut StdRng,
) -> Action {
    actions.clear();
    run.options(actions);
    let i = search::instinctive(&Bout(*run), actions, focus, odds, rng);
    actions[i]
}
