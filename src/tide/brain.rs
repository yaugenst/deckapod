//! How the computer plays. It lists the few moves that make sense, orders them
//! by rules of thumb, and judges a run by how well its hands would score against
//! the tides to come. All of it reads the same shell definitions as the rules.
use super::{
    cards::*,
    score::{Made, wears},
    *,
};
use crate::search::{Game, Settings};
use rand::{Rng, rngs::StdRng};
use std::cell::{Cell, RefCell};

pub const FEATURES: usize = 9;

/// Fitted by `deckapod tide tune` on runs the computer played.
pub fn weights() -> [f32; FEATURES] {
    [4.402, 1.034, -1.24, 0.23, 0.906, 0.249, 0.38, 0.179, -6.442]
}

/// How the computer searches, unless told otherwise.
pub fn settings() -> Settings {
    Settings {
        explore: 0.5,
        horizon: 1,
        focus: 4.,
    }
}

/// A run as the computer sees it: with a short list of moves instead of the
/// hundreds of ways to pick cards.
#[derive(Clone, Debug)]
pub struct Mind {
    pub run: Run,
    /// A move to consider beside its own ideas.
    also: Option<Action>,
    /// The moves of the current position with their odds. The search asks for
    /// both, one after the other.
    ideas: RefCell<Vec<(Action, f32)>>,
    /// What hands are worth. It takes a while to work out, and playing on
    /// barely changes it before the next stall.
    power: Cell<Option<Power>>,
    /// The shells stand in the best order, as far as it can tell.
    arranged: Cell<bool>,
}

impl Mind {
    pub fn new(run: Run) -> Self {
        Self {
            run,
            also: None,
            ideas: RefCell::default(),
            power: Cell::default(),
            arranged: Cell::default(),
        }
    }
    pub fn considering(run: Run, action: Action) -> Self {
        Self {
            also: Some(action),
            ..Self::new(run)
        }
    }
}

/// Two moves are the same if they pick cards that look the same.
fn key(run: &Run, action: Action) -> u64 {
    let look = |cards: u16| {
        places(cards).fold(0u64, |sum, i| {
            let c = run.hand[i];
            let code = u64::from(c.rank) << 8 | (c.suit as u64) << 4 | c.coat as u64;
            sum.wrapping_add(mix(code + 1))
        })
    };
    let shell = |at: u8| u64::from(run.shelf[usize::from(at)].shell);
    let (tag, rest) = match action {
        Action::Play(cards) => (1, look(cards)),
        Action::Discard(cards) => (2, look(cards)),
        Action::Pour { bottle, cards } => {
            let bottle = run.kit[usize::from(bottle)];
            (3, look(cards) ^ u64::from(bottle) << 1)
        }
        Action::Buy(at) => match run.offers[usize::from(at)].0 {
            Ware::Shell(i) => (4, i.into()),
            Ware::Star(kind) => (5, kind as u64),
            Ware::Bottle(i) => (6, i.into()),
        },
        Action::Sell(at) => (7, shell(at)),
        Action::Shift { from, to } => (8, shell(from) << 8 | u64::from(to)),
        Action::Reroll => (9, 0),
        Action::Leave => (10, 0),
    };
    mix(rest ^ tag << 56)
}

impl Game for Mind {
    type Action = Action;
    fn actor(&self) -> Option<usize> {
        matches!(self.run.phase, Phase::Tide | Phase::Stall).then_some(0)
    }
    fn actions(&self, out: &mut Vec<Action>) {
        let mut ideas = self.ideas.borrow_mut();
        ideas.clear();
        let power = self.power.get().unwrap_or_else(|| self.run.power());
        self.power.set(Some(power));
        match self.run.phase {
            Phase::Tide => Table::new(&self.run, power).ideas(&mut ideas),
            _ => {
                browse(&self.run, power, self.arranged.get(), &mut ideas);
                let shifts = |a: &(Action, f32)| matches!(a.0, Action::Shift { .. });
                self.arranged.set(!ideas.iter().any(shifts));
            }
        }
        if let Some(also) = self.also
            && !ideas
                .iter()
                .any(|&(a, _)| key(&self.run, a) == key(&self.run, also))
        {
            ideas.push((also, 0.));
        }
        out.extend(ideas.iter().map(|&(a, _)| a));
    }
    fn apply(&mut self, action: Action) {
        self.run.apply(action, &mut ());
        self.also = None;
        if !matches!(
            action,
            Action::Play(_) | Action::Discard(_) | Action::Reroll
        ) {
            self.power.set(None);
        }
        if matches!(
            action,
            Action::Buy(_) | Action::Sell(_) | Action::Pour { .. }
        ) {
            self.arranged.set(false);
        }
    }
    fn key(&self, action: Action) -> u64 {
        key(&self.run, action)
    }
    fn redeal(&mut self, _: usize, rng: &mut StdRng) {
        self.run.reseed(rng.random());
    }
    fn instinct(&self, actions: &[Action], out: &mut Vec<f32>) {
        let ideas = self.ideas.borrow();
        let odds = |a: &Action| ideas.iter().find(|i| i.0 == *a).map_or(0., |i| i.1);
        out.extend(actions.iter().map(odds));
    }
    /// A tide and the stall after it count one each.
    fn clock(&self) -> u32 {
        let stall = u32::from(self.run.phase == Phase::Stall);
        2 * u32::from(self.run.tide) - stall
    }
    fn scores(&self, out: &mut Vec<f32>) {
        out.push(self.run.outlook());
    }
}

/// An imagined hand of eight, five of them played, for each kind worth aiming at.
struct Model {
    kind: Kind,
    /// Ranks from high to low. The first `scoring` ones make the hand.
    ranks: [u8; 5],
    scoring: u8,
    /// How often a hand of this kind is there when you want it.
    odds: f32,
}
const fn model(kind: Kind, ranks: [u8; 5], scoring: u8, odds: f32) -> Model {
    Model {
        kind,
        ranks,
        scoring,
        odds,
    }
}
const MODELS: [Model; 11] = [
    model(Kind::High, [14, 9, 7, 4, 2], 1, 1.),
    model(Kind::Pair, [12, 12, 8, 5, 3], 2, 0.6),
    model(Kind::Pair, [8, 8, 5, 3, 2], 2, 0.9),
    model(Kind::TwoPair, [11, 11, 6, 6, 3], 4, 0.4),
    model(Kind::Three, [13, 13, 13, 7, 2], 3, 0.07),
    model(Kind::Three, [7, 7, 7, 4, 2], 3, 0.11),
    model(Kind::Straight, [10, 9, 8, 7, 6], 5, 0.22),
    model(Kind::Flush, [13, 10, 8, 5, 3], 5, 0.5),
    model(Kind::FullHouse, [10, 10, 10, 6, 6], 5, 0.14),
    model(Kind::Four, [9, 9, 9, 9, 4], 4, 0.04),
    model(Kind::StraightFlush, [9, 8, 7, 6, 5], 5, 0.01),
];
/// Cards that stay in hand meanwhile.
const HELD: [(u8, Suit); 3] = [(12, Suit::Hearts), (6, Suit::Spades), (3, Suit::Diamonds)];

/// Which kinds a kind contains, as for shells that ask.
fn contained(kind: Kind) -> u16 {
    use Kind::*;
    let kinds: &[Kind] = match kind {
        High => &[],
        Pair => &[],
        TwoPair => &[Pair],
        Three => &[Pair],
        Straight | Flush => &[],
        FullHouse => &[Pair, TwoPair, Three],
        Four => &[Pair, Three],
        StraightFlush => &[Straight, Flush],
        Five => &[Pair, Three, Four],
    };
    kinds
        .iter()
        .fold(1 << kind as u16 | 1, |mask, &k| mask | 1 << k as u16)
}

/// What hands of each kind would score now, and how strong that makes the run.
#[derive(Clone, Copy, Debug)]
pub struct Power {
    pub kinds: [f32; KINDS],
    /// What a typical hand is worth when you can pick among those you get.
    pub hand: f32,
}

/// The suits of all cards of a run, which shells do not change.
#[derive(Clone, Copy, Debug)]
struct Mix {
    suits: [f32; 4],
    foamy: f32,
    cards: f32,
}
impl Mix {
    fn new(run: &Run) -> Self {
        let mut mix = Self {
            suits: [0.; 4],
            foamy: 0.,
            cards: 0.,
        };
        for card in run.owned() {
            mix.cards += 1.;
            match card.coat {
                Coat::Foamy => mix.foamy += 1.,
                _ => mix.suits[card.suit as usize] += 1.,
            }
        }
        mix
    }
    fn share(&self, suit: usize, rules: Rules) -> f32 {
        // The other suit of the same color is its neighbor.
        let twin = if rules.blend {
            self.suits[suit ^ 1]
        } else {
            0.
        };
        (self.suits[suit] + twin + self.foamy) / self.cards.max(1.)
    }
}

impl Run {
    pub fn power(&self) -> Power {
        self.strength(&Mix::new(self))
    }

    fn strength(&self, mix: &Mix) -> Power {
        // The first hand of a tide, and the last with everything used up.
        let mut run = *self;
        run.phase = Phase::Stall;
        run.pinched = None;
        run.hands = self.lib.hands;
        run.discards = self.lib.discards.saturating_sub(1);
        run.used = 0;
        let early = run.prospects(mix);
        let minds = |e: &Effect| {
            let t = &e.test;
            t.last_hand || t.no_discards || t.fresh || e.per == Some(Count::Discards)
        };
        if !(0..run.shelf.len()).any(|i| run.shell(i).effects.iter().any(minds)) {
            return early;
        }
        run.hands = 1;
        run.discards = 0;
        run.used = u16::MAX;
        let late = run.prospects(mix);
        let mix = |a: f32, b: f32| 0.7 * a + 0.3 * b;
        Power {
            kinds: std::array::from_fn(|i| mix(early.kinds[i], late.kinds[i])),
            hand: mix(early.hand, late.hand),
        }
    }

    fn prospects(&self, mix: &Mix) -> Power {
        let scene = self.scene();
        let rules = scene.rules;
        let some = |f: fn(&Effect) -> bool| {
            (0..self.shelf.len()).any(|i| self.shell(i).effects.iter().any(f))
        };
        // Most shells do not care about these, so look only when one does.
        let suited = some(|e| e.test.suit.is_some());
        let small = some(|e| e.when == When::Held || e.test.max_cards.is_some());
        let mut kinds = [0f32; KINDS];
        let mut found = [(0f32, 0f32); MODELS.len() + 3];
        let mut n = 0;
        let mut judge = |m: &Model, suit: Option<Suit>, odds: f32| {
            let mut hand = [Card::default(); 8];
            for (i, &rank) in m.ranks.iter().enumerate() {
                let suit = suit.unwrap_or(SUITS[(i + usize::from(rank)) % 4]);
                hand[i] = Card {
                    id: 0,
                    rank,
                    suit,
                    coat: Coat::None,
                };
            }
            for (card, (rank, suit)) in hand[5..].iter_mut().zip(HELD) {
                *card = Card {
                    rank,
                    suit,
                    ..*card
                };
            }
            let scoring = if rules.every { 5 } else { m.scoring };
            let made = Made {
                kind: m.kind,
                scoring: (1 << scoring) - 1,
                contains: contained(m.kind),
            };
            // A small hand can leave the other cards at home.
            let play = |cards| scene.score(&hand, cards, made, &mut ()).total() as f32;
            let mut score = play(0b11111);
            if small && m.scoring <= 3 && !rules.every {
                score = score.max(play((1 << m.scoring) - 1));
            }
            let best = &mut kinds[m.kind as usize];
            *best = best.max(score);
            found[n] = (score, odds);
            n += 1;
        };
        let easier = |yes: bool| if yes { 1.7 } else { 1. };
        for m in &MODELS {
            match m.kind {
                Kind::Flush => {
                    let odds: [f32; 4] = std::array::from_fn(|suit| {
                        let share = mix.share(suit, rules);
                        2. * share * share * easier(rules.short)
                    });
                    if suited {
                        for (suit, odds) in SUITS.into_iter().zip(odds) {
                            judge(m, Some(suit), odds.min(0.95));
                        }
                    } else {
                        judge(m, Some(Suit::Clubs), odds.iter().sum::<f32>().min(0.95));
                    }
                }
                Kind::Straight => {
                    let odds = m.odds * easier(rules.short) * easier(rules.skips);
                    judge(m, None, odds.min(0.9));
                }
                Kind::StraightFlush => judge(m, Some(Suit::Hearts), m.odds),
                _ => judge(m, None, m.odds),
            }
        }
        // The best kind you happen to have is the one you play.
        found.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let (mut hand, mut left) = (0., 1.);
        for (score, odds) in found {
            hand += left * odds * score;
            left *= 1. - odds;
        }
        Power { kinds, hand }
    }

    pub fn features(&self) -> [f32; FEATURES] {
        let rules = self.rules();
        let power = self.power().hand;
        let hands = f32::from((self.lib.hands as i8 + rules.hands).max(1) as u8);
        let last = self.lib.tides() - 1;
        let margin = |tide: u8| {
            let height = self.height(tide.min(last)) as f32;
            (power * hands / height).ln().clamp(-3., 4.)
        };
        let coats = self.owned().filter(|c| c.coat != Coat::None).count();
        let pearls = f32::from(self.pearls.clamp(0, 40));
        [
            1.,
            margin(self.tide),
            margin(self.tide + 2),
            margin(self.tide + 5),
            margin(last),
            pearls / 10.,
            coats as f32 / 5.,
            (f32::from(self.lib.discards as i8 + rules.discards + rules.hand)) - 3.,
            f32::from(self.tide) / f32::from(last),
        ]
    }

    /// The share of all tides this run should beat in the end. Exact when it is
    /// over.
    pub fn outlook(&self) -> f32 {
        let all = f32::from(self.lib.tides());
        let done = f32::from(self.tide) / all;
        match self.phase {
            Phase::Won => 1.,
            Phase::Lost => done,
            _ => {
                let sum: f32 = (self.features().iter().zip(self.lib.weights))
                    .map(|(x, w)| x * w)
                    .sum();
                done + (1. - done) / (1. + (-sum).exp())
            }
        }
    }
}

/// The chance of at least `need` hits in `tries` with odds `p` each.
fn chance(need: u32, tries: u32, p: f32) -> f32 {
    if need == 0 {
        return 1.;
    }
    if need > tries || p <= 0. {
        return 0.;
    }
    // Take away the chances of 0, 1, … hits.
    let mut term = (1. - p).powi(tries as i32);
    let mut miss = term;
    for k in 1..need {
        term *= (tries - k + 1) as f32 / k as f32 * p / (1. - p).max(1e-6);
        miss += term;
    }
    (1. - miss).clamp(0., 1.)
}

/// Rules out most sets of cards at a glance, before the exact look at the rest.
pub(super) struct Glance {
    every: bool,
    need: u32,
    /// The widest gap between the ends of a straight.
    span: u8,
    ranks: [u8; HAND],
    /// The suits each card counts as, one bit each.
    suits: [u8; HAND],
}
impl Glance {
    pub(super) fn new(hand: &[Card], rules: Rules) -> Self {
        let need = if rules.short { 4 } else { PLAY };
        let mut look = Self {
            every: rules.every,
            need,
            span: (need as u8 - 1) * if rules.skips { 2 } else { 1 },
            ranks: [0; HAND],
            suits: [0; HAND],
        };
        for (i, &card) in hand.iter().enumerate() {
            look.ranks[i] = card.rank;
            for (bit, suit) in SUITS.into_iter().enumerate() {
                look.suits[i] |= u8::from(wears(card, suit, rules)) << bit;
            }
        }
        look
    }
    /// Whether all of these cards might count. Equal ranks are neighbors.
    pub(super) fn promising(&self, cards: u16) -> bool {
        let n = cards.count_ones();
        if n == 1 || self.every {
            return true;
        }
        let (mut suits, mut pairs, mut lone) = (0b1111, 0, false);
        let (mut last, mut same) = (0, 2);
        let mut rest = cards;
        while rest != 0 {
            let i = rest.trailing_zeros() as usize;
            rest &= rest - 1;
            suits &= self.suits[i];
            if self.ranks[i] == last {
                same += 1;
                pairs += 1;
            } else {
                lone |= same == 1;
                (last, same) = (self.ranks[i], 1);
            }
        }
        lone |= same == 1;
        if !lone {
            return true;
        }
        if n < self.need {
            return false;
        }
        // Four of a suit and four in a row can overlap in many ways.
        if n > self.need {
            return true;
        }
        let top = self.ranks[cards.trailing_zeros() as usize];
        let second = self.ranks[(cards & (cards - 1)).trailing_zeros() as usize];
        let run = top - last <= self.span || top == 14 && second <= 1 + self.span;
        suits != 0 || pairs == 0 && run
    }
}

/// One decision during a tide.
struct Table<'a> {
    run: &'a Run,
    scene: Scene<'a>,
    power: Power,
    /// Points still needed, and per hand left.
    need: f64,
    /// The best hand of each kind that is there right now.
    best: [(f64, u16); KINDS],
}

/// Cards to keep in hope of something better.
struct Plan {
    keep: u16,
    /// The expected worth of the next hand.
    worth: f32,
}

impl<'a> Table<'a> {
    fn new(run: &'a Run, power: Power) -> Self {
        let scene = run.scene();
        let mut best = [(0., 0); KINDS];
        let look = Glance::new(&run.hand, scene.rules);
        for cards in 1u16..1 << run.hand.len() {
            if cards.count_ones() > PLAY || !look.promising(cards) {
                continue;
            }
            let made = score::made(&run.hand, cards, scene.rules);
            // Cards that add nothing come later.
            if made.scoring != cards {
                continue;
            }
            let score = scene.score(&run.hand, cards, made, &mut ()).total();
            let known = &mut best[made.kind as usize];
            if score > known.0 || known.1 == 0 {
                *known = (score, cards);
            }
        }
        Self {
            run,
            scene,
            power,
            need: (run.target() - run.score).max(1.),
            best,
        }
    }

    /// How good it is to add this much, on the scale of the odds.
    fn use_of(&self, score: f64) -> f32 {
        let hands = f64::from(self.run.hands);
        if score >= self.need {
            return 9.;
        }
        if self.run.hands == 1 {
            // Coming close is no help, but shows which hand has potential.
            return -6. + (score / self.need) as f32;
        }
        let share = score / (self.need / hands);
        4. * (share.min(1.5) as f32) + (share.max(1.).ln() as f32)
    }

    fn ideas(&self, out: &mut Vec<(Action, f32)>) {
        let run = self.run;
        let all: u16 = (1 << run.hand.len()) - 1;
        let mut top: Vec<(f64, u16)> = self.best.iter().copied().filter(|b| b.1 != 0).collect();
        top.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let plans = self.plans(top[0]);
        // Cards no plan wants can come along with a small hand.
        let wanted = plans.first().map_or(0, |p| p.keep);
        let mut plays = vec![];
        for &(score, cards) in top.iter().take(4) {
            let full = self.fill_up(cards, all & !cards & !wanted);
            if full != cards {
                let filled = self.scene.tally(full, &mut ()).total();
                if filled < score || run.visitor().is_some_and(|g| g.toll > 0) {
                    plays.push((score, cards));
                }
                plays.push((filled, full));
            } else {
                plays.push((score, cards));
            }
        }
        let stale = run.visitor().is_some_and(|g| g.once);
        for (score, cards) in plays {
            let kind = score::made(&run.hand, cards, self.scene.rules).kind;
            let score = if stale && run.used & 1 << kind as u16 != 0 {
                0.
            } else {
                score
            };
            self.offer(Action::Play(cards), self.use_of(score), out);
        }
        for plan in &plans {
            let cards = self.fill_up(0, all & !plan.keep);
            if cards == 0 {
                continue;
            }
            if run.discards > 0 {
                self.offer(
                    Action::Discard(cards),
                    self.use_of(plan.worth.into()) - 1.2,
                    out,
                );
            } else if run.hands > 1 {
                // Playing the rest works like a discard, at the price of a hand.
                self.offer(
                    Action::Play(cards),
                    self.use_of(plan.worth.into()) - 4.,
                    out,
                );
            }
        }
        if out.is_empty() {
            // A guest that wants five cards takes even those worth keeping.
            let cards = self.fill_up(top[0].1, all & !top[0].1);
            let cards = if run.legal(Action::Play(cards)) {
                cards
            } else {
                all & 0b11111
            };
            out.push((Action::Play(cards), 0.));
        }
        for (i, &bottle) in run.kit.iter().enumerate() {
            let bottle = &run.lib.bottles[usize::from(bottle)];
            let cards = self.pick(bottle, top[0].1, all);
            let action = Action::Pour {
                bottle: i as u8,
                cards,
            };
            self.offer(action, pour_odds(run, bottle.pour, 14.), out);
        }
    }

    fn offer(&self, action: Action, odds: f32, out: &mut Vec<(Action, f32)>) {
        if self.run.legal(action) && !out.iter().any(|&(a, _)| a == action) {
            out.push((action, odds));
        }
    }

    /// Add cards from `spare`, the lowest first, up to five.
    fn fill_up(&self, mut cards: u16, spare: u16) -> u16 {
        for i in falling(spare) {
            if cards.count_ones() == PLAY {
                break;
            }
            // Some cards do more in the hand than on the table.
            if self.run.hand[i].coat != Coat::Anchor {
                cards |= 1 << i;
            }
        }
        cards
    }

    /// What to hope for, the best hope first.
    fn plans(&self, now: (f64, u16)) -> Vec<Plan> {
        let Self {
            run, scene, power, ..
        } = self;
        let rules = scene.rules;
        let hand = &run.hand;
        let left = run.deck.len().max(1) as f32;
        let need = if rules.short { 4 } else { 5 };
        let blank = |i: usize| run.blank(hand[i]);
        let of = |f: &dyn Fn(Card) -> bool| {
            (0..hand.len())
                .filter(|&i| f(hand[i]))
                .fold(0u16, |m, i| m | 1 << i)
        };
        let (mut ranks, mut suits) = ([0u8; 15], [0u8; 4]);
        for &card in run.deck.iter() {
            ranks[usize::from(card.rank)] += 1;
            for (n, suit) in suits.iter_mut().zip(SUITS) {
                *n += u8::from(wears(card, suit, rules));
            }
        }
        // Later discards replace what the first one missed.
        let draws = |kept: u32, p: f32| {
            let once = (hand.len() as u32 - kept)
                .min(PLAY)
                .min(run.deck.len() as u32);
            let more = f32::from(run.discards.saturating_sub(1).min(2)) * (1. - p);
            once + (once as f32 * more * 0.7) as u32
        };
        let fallback = (now.0 as f32).min(power.kinds[Kind::Pair as usize]) * 0.8;
        let hope = |kind: Kind, p: f32| p * power.kinds[kind as usize] + (1. - p) * fallback;
        let mut plans = vec![];
        for suit in SUITS {
            let keep = of(&|c| wears(c, suit, rules) && !run.blank(c));
            let have = keep.count_ones();
            if (2..need).contains(&have) {
                let p = f32::from(suits[suit as usize]) / left;
                let odds = chance(need - have, draws(have, p), p);
                plans.push(Plan {
                    keep,
                    worth: hope(Kind::Flush, odds * 1.3),
                });
            }
        }
        for low in 1..=(15 - need as u8) {
            let (mut keep, mut missing, mut outs) = (0u16, 0, 0.);
            for rank in low..low + need as u8 {
                let is = |c: u8| c == rank || rank == 1 && c == 14;
                match (0..hand.len()).find(|&i| is(hand[i].rank) && !blank(i)) {
                    Some(i) => keep |= 1 << i,
                    None => {
                        missing += 1;
                        outs += f32::from(ranks[if rank == 1 { 14 } else { usize::from(rank) }]);
                    }
                }
            }
            if (1..=2).contains(&missing) {
                let p = outs / left;
                let mut odds = chance(missing, draws(keep.count_ones(), p), p);
                if missing == 2 {
                    // Two of the same rank do not help.
                    odds *= 0.55;
                }
                plans.push(Plan {
                    keep,
                    worth: hope(Kind::Straight, odds * 1.3),
                });
            }
        }
        // Pairs and better, or else the highest cards.
        let same = |i: usize| hand.iter().filter(|c| c.rank == hand[i].rank).count();
        let mut groups = 0u16;
        let (mut most, mut pairs) = (1, 0);
        for i in (0..hand.len()).filter(|&i| !blank(i)) {
            let n = same(i);
            if n >= 2 {
                groups |= 1 << i;
                most = most.max(n);
                pairs += usize::from(i == 0 || hand[i - 1].rank != hand[i].rank);
            }
        }
        if groups.count_ones() > PLAY {
            groups &= now.1;
        }
        let tries = draws(groups.count_ones(), 0.1);
        let any = |outs: f32| chance(1, tries, outs / left);
        match (most, pairs) {
            (1, _) => {
                let keep = places((1 << hand.len()) - 1).filter(|&i| !blank(i)).take(2);
                let keep = keep.fold(0, |m, i| m | 1 << i);
                plans.push(Plan {
                    keep,
                    worth: hope(Kind::Pair, 0.8),
                });
            }
            (2, 1) => {
                let (two, three) = (any(12.), any(2.));
                let worth = hope(Kind::TwoPair, two).max(hope(Kind::Three, three));
                let worth = worth + three * 0.3 * power.kinds[Kind::Three as usize];
                plans.push(Plan {
                    keep: groups,
                    worth,
                });
            }
            (2, _) => plans.push(Plan {
                keep: groups,
                worth: hope(Kind::FullHouse, any(4.)),
            }),
            (3, 1) => {
                let worth = hope(Kind::FullHouse, any(9.)).max(hope(Kind::Four, any(1.)));
                plans.push(Plan {
                    keep: groups,
                    worth,
                });
            }
            _ => plans.push(Plan {
                keep: groups,
                worth: now.0 as f32,
            }),
        }
        plans.sort_unstable_by(|a, b| b.worth.total_cmp(&a.worth));
        plans.truncate(5);
        plans
    }

    /// Cards for a bottle.
    fn pick(&self, bottle: &Bottle, play: u16, all: u16) -> u16 {
        let hand = &self.run.hand;
        let n = usize::from(bottle.cards);
        let plain = |i: &usize| hand[*i].coat == Coat::None;
        let gather =
            |places: &mut dyn Iterator<Item = usize>| places.take(n).fold(0u16, |m, i| m | 1 << i);
        match bottle.pour {
            Pour::Coat(Coat::Anchor | Coat::Gilded) => {
                gather(&mut falling(all & !play).filter(plain))
            }
            Pour::Coat(Coat::Foamy) => gather(&mut places(all & !play).filter(plain)),
            Pour::Coat(_) => gather(&mut places(play).chain(places(all & !play)).filter(plain)),
            Pour::Dye(suit) => gather(&mut places(all).filter(|&i| hand[i].suit != suit)),
            Pour::Raise => {
                let near = |i: &usize| hand.iter().any(|c| c.rank == hand[*i].rank + 1);
                let rest = |i: &usize| !near(i) && hand[*i].rank < 14;
                gather(&mut places(all).filter(near).chain(places(all).filter(rest)))
            }
            Pour::Destroy => gather(&mut falling(all & !play)),
            Pour::Copy => {
                let coated = places(all).filter(|i| !plain(i));
                gather(&mut coated.chain(places(play)))
            }
            _ => 0,
        }
    }
}

fn pour_odds(run: &Run, pour: Pour, ready: f32) -> f32 {
    match pour {
        // Worth waiting until there is something to double.
        Pour::Riches(most) => f32::from(run.pearls.min(most)) / 2. - 3.,
        _ => ready,
    }
}

/// How much a shell is worth beside what it adds to a hand.
fn extras(shell: &Shell) -> f32 {
    let mut worth = 0.2 * f32::from(shell.rules.hand)
        + 0.17 * f32::from(shell.rules.discards)
        + 0.5 * f32::from(shell.rules.hands);
    for e in &shell.effects {
        worth += match (e.when, e.act) {
            (When::End, Act::Pearls(n)) => 0.09 * f32::from(n),
            (_, Act::Pearls(n)) => 0.14 * f32::from(n),
            (_, Act::Grow(_) | Act::Eat(_)) => 0.25,
            (_, Act::Break) => -0.1,
            _ => 0.,
        };
    }
    worth
}

/// One decision at the stall.
fn browse(run: &Run, power: Power, arranged: bool, out: &mut Vec<(Action, f32)>) {
    let now = power.hand.max(1.);
    let mix = Mix::new(run);
    let gain = |changed: &Run| (changed.strength(&mix).hand / now).ln();
    // Early on a pearl can still earn others.
    let worth_of_pearls =
        0.016 * f32::from(run.lib.tides() - run.tide) / f32::from(run.lib.tides());
    out.push((Action::Leave, 0.));
    let odds = |gain: f32, price: i16| 30. * (gain - worth_of_pearls * f32::from(price)) - 0.5;
    let add = |run: &Run, shell: u8| {
        let mut next = *run;
        next.shelve(shell);
        gain(&next) + extras(&run.lib.shells[usize::from(shell)])
    };
    // On a full shelf something has to go first: the shell that is missed least.
    let mut weakest: Option<(f32, usize, Run)> = None;
    if run.shelf.full() && run.offers.iter().any(|o| matches!(o.0, Ware::Shell(_))) {
        for at in 0..run.shelf.len() {
            let mut next = *run;
            next.shelf.remove(at);
            let loss = extras(run.shell(at)) - gain(&next);
            if weakest.is_none_or(|(least, ..)| loss < least) {
                weakest = Some((loss, at, next));
            }
        }
    }
    let mut wish: Option<(f32, u8)> = None;
    for (i, &(ware, price)) in run.offers.iter().enumerate() {
        let action = Action::Buy(i as u8);
        let worth = match ware {
            Ware::Shell(shell) if run.shelf.full() => {
                if let Some((_, at, next)) = &weakest
                    && price <= run.pearls + run.price(*at)
                {
                    let swap = add(next, shell) - extras(run.shell(*at));
                    let sure = swap - worth_of_pearls * f32::from(price - run.price(*at));
                    if sure > 0.05 && wish.is_none_or(|w| sure > w.0) {
                        wish = Some((sure, *at as u8));
                    }
                }
                continue;
            }
            _ if !run.legal(action) => continue,
            Ware::Shell(shell) => add(run, shell),
            Ware::Star(kind) => {
                let mut next = *run;
                next.star(kind, &mut ());
                gain(&next)
            }
            Ware::Bottle(bottle) => match run.lib.bottles[usize::from(bottle)].pour {
                Pour::Riches(most) => 0.02 * f32::from(run.pearls.min(most) - 4),
                Pour::Shell if run.shelf.full() => -0.2,
                Pour::Shell => 0.25,
                _ => 0.3,
            },
        };
        out.push((action, odds(worth, price)));
    }
    if let Some((sure, at)) = wish {
        out.push((Action::Sell(at), 30. * sure - 0.5));
    }
    if run.legal(Action::Reroll) {
        let spare = f32::from(run.pearls - run.reroll_price()) / 7.;
        out.push((Action::Reroll, spare.min(4.) - 2.5));
    }
    for (i, &bottle) in run.kit.iter().enumerate() {
        let action = Action::Pour {
            bottle: i as u8,
            cards: 0,
        };
        if run.legal(action) {
            let pour = run.lib.bottles[usize::from(bottle)].pour;
            out.push((action, pour_odds(run, pour, 5.)));
        }
    }
    // Neighbors only matter to shells that look at them.
    if !arranged && (0..run.shelf.len()).any(|i| run.shell(i).link.is_some()) {
        let mut best = (0.04, None);
        for from in 0..run.shelf.len() as u8 {
            for to in 0..run.shelf.len() as u8 {
                let action = Action::Shift { from, to };
                if run.legal(action) {
                    let mut next = *run;
                    next.apply(action, &mut ());
                    let gain = gain(&next);
                    if gain > best.0 {
                        best = (gain, Some(action));
                    }
                }
            }
        }
        if let (gain, Some(action)) = best {
            out.push((action, 6. + gain));
        }
    }
}
