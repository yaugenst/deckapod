//! Many games at once, as numbers, for programs that learn by playing.
//!
//! A game that implements [`Learn`] can be run by [`Batch`]: it deals, checks
//! and applies moves, plays any built-in opponents and writes one row of numbers
//! per game. Everything a caller needs crosses [`Games`], so a binding for
//! another language has nothing left to do but pass arrays along.
use crate::search::{Game, Line, Search, Settings};
use anyhow::{Context, Result, bail, ensure};
use rand::{Rng, SeedableRng, rngs::StdRng};
use rayon::prelude::*;
use serde_json::Value;

/// Columns of a row in order, each with a name and a width.
pub type Layout = Vec<(&'static str, usize)>;

/// What the numbers of a game mean. The same for every match.
pub struct Guide {
    pub numbers: Layout,
    /// Columns that hold card numbers instead of amounts. May be empty.
    pub cards: Layout,
    /// One name for each action.
    pub actions: Vec<String>,
    /// One name for each card number.
    pub names: Vec<String>,
    /// What is printed on each card, one row of `traits` per card number.
    pub traits: Vec<String>,
    pub features: Vec<f32>,
}

/// Fills one row from left to right. It starts out as zeros, and amounts should
/// stay between -10 and 10.
pub struct Row<'a, T>(std::slice::IterMut<'a, T>);
impl<'a, T> Row<'a, T> {
    pub fn new(row: &'a mut [T]) -> Self {
        Self(row.iter_mut())
    }
    pub fn put(&mut self, x: T) {
        *self.0.next().expect("a row is as wide as its layout") = x;
    }
    pub fn put_all(&mut self, xs: impl IntoIterator<Item = T>) {
        xs.into_iter().for_each(|x| self.put(x));
    }
    /// Leave zeros.
    pub fn skip(&mut self, n: usize) {
        if n > 0 {
            self.0.nth(n - 1).expect("a row is as wide as its layout");
        }
    }
    pub fn flag(&mut self, on: bool)
    where
        T: From<bool>,
    {
        self.put(on.into());
    }
}

pub trait Learn: Game<Action: Send + Sync> + Send + Sync {
    /// What stays the same from match to match, such as the card set.
    type Rules: Send + Sync;
    const SEATS: usize;
    /// A game this long, by `clock`, counts as over.
    const LIMIT: u32 = u32::MAX;
    /// How the search plays this game.
    fn settings() -> Settings;
    fn guide(rules: &Self::Rules) -> Guide;
    fn deal(rules: &Self::Rules, seed: u64) -> Self;
    /// Position of an action in the guide's list. No two legal actions share one.
    fn number(&self, action: Self::Action) -> usize;
    /// Write what `seat` can see, from its own point of view, so that one player
    /// can learn both sides. A redeal for that seat must not change any of it.
    fn observe(&self, seat: usize, numbers: &mut Row<f32>, cards: &mut Row<i32>);
}

/// Who chooses the moves that the caller does not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Player {
    /// Any legal move.
    Random,
    /// Always the first idea of the search, without searching.
    Instinct,
    /// The crab, thinking for this many iterations a move.
    Search(usize),
}
impl Player {
    fn choose<G: Learn>(self, game: &G, legal: &[G::Action], rng: &mut StdRng) -> G::Action {
        match self {
            _ if legal.len() == 1 => legal[0],
            Self::Random => legal[rng.random_range(0..legal.len())],
            Self::Instinct => {
                let mut odds = vec![];
                game.instinct(legal, &mut odds);
                let best = (0..legal.len()).max_by(|&a, &b| odds[a].total_cmp(&odds[b]));
                legal[best.expect("a legal move")]
            }
            Self::Search(n) => think(game, n, rng).0[0].action,
        }
    }
}
impl std::str::FromStr for Player {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        Ok(match s {
            "random" => Self::Random,
            "instinct" => Self::Instinct,
            _ => match s.parse() {
                Ok(n) if n > 0 => Self::Search(n),
                _ => bail!("a player is \"random\", \"instinct\" or a number of iterations"),
            },
        })
    }
}

/// Every line from the seat to move, most trusted first, and what it expects.
fn think<G: Learn>(game: &G, n: usize, rng: &mut StdRng) -> (Vec<Line<G::Action>>, f64) {
    let seat = game.actor().expect("a game in progress");
    let mut search = Search::new(game.clone(), seat, rng.random(), G::settings());
    search.run(n);
    (search.lines(), search.value())
}

/// One row per game, side by side.
pub struct View {
    pub numbers: Vec<f32>,
    pub cards: Vec<i32>,
    /// One where an action is legal. All zeros for a player who has to wait.
    pub mask: Vec<i8>,
    /// Whose view this is.
    pub seat: Vec<i64>,
}

/// What the last step brought.
pub struct Outcome {
    /// One column per seat: 1 for a win, -1 for a loss, else 0.
    pub reward: Vec<f32>,
    pub done: Vec<bool>,
}

/// What a search makes of each position.
pub struct Advice {
    /// The share of the search spent on each action.
    pub policy: Vec<f32>,
    /// The reward it expects for the seat to move.
    pub value: Vec<f32>,
}

/// A batch of any game.
pub trait Games: Send + Sync {
    fn guide(&self) -> &Guide;
    fn count(&self) -> usize;
    fn seats(&self) -> usize;
    /// Deal every game anew. Without a seed, the shuffles carry on.
    fn reset(&mut self, seed: Option<u64>);
    /// Play one action in each game. If any is illegal, none of them happen.
    fn step(&mut self, actions: &[i64]) -> Result<Outcome>;
    /// What one seat sees, or in each game the seat to move.
    fn view(&self, seat: Option<usize>) -> View;
    /// Let a built-in player pick an action in each game.
    fn choose(&mut self, player: Player) -> Vec<i64>;
    fn search(&mut self, iterations: usize) -> Advice;
}

struct Slot<G: Learn> {
    game: G,
    legal: Vec<G::Action>,
    rng: StdRng,
}

impl<G: Learn> Slot<G> {
    fn over(&self) -> bool {
        self.legal.is_empty()
    }
    fn refresh(&mut self) {
        self.legal.clear();
        if self.game.actor().is_some() && self.game.clock() < G::LIMIT {
            self.game.actions(&mut self.legal);
        }
    }
    /// Let the others move until it is seat 0's turn or the game is over.
    fn settle(&mut self, rival: Option<Player>) {
        self.refresh();
        while let Some(rival) = rival
            && !self.over()
            && self.game.actor() != Some(0)
        {
            let action = rival.choose(&self.game, &self.legal, &mut self.rng);
            self.game.apply(action);
            self.refresh();
        }
    }
    fn deal(&mut self, rules: &G::Rules, rival: Option<Player>) {
        loop {
            self.game = G::deal(rules, self.rng.random());
            self.settle(rival);
            // A rival can win before anyone else has had a turn. Nobody can
            // learn from that, so deal again.
            if !self.over() {
                return;
            }
        }
    }
    fn find(&self, number: i64) -> Option<G::Action> {
        let same = |a: &G::Action| self.game.number(*a) as i64 == number;
        self.legal.iter().copied().find(same)
    }
}

pub struct Batch<G: Learn> {
    rules: G::Rules,
    guide: Guide,
    slots: Vec<Slot<G>>,
    /// Plays every seat but the first.
    rival: Option<Player>,
    /// Deal the next game as soon as one ends.
    endless: bool,
}

fn width(layout: &Layout) -> usize {
    layout.iter().map(|(_, n)| n).sum()
}

/// Cut a buffer into rows, even when they are empty.
fn rows<T>(mut data: &mut [T], width: usize, count: usize) -> Vec<&mut [T]> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let (row, rest) = data.split_at_mut(width);
        out.push(row);
        data = rest;
    }
    out
}

fn heavy(player: Option<Player>) -> bool {
    matches!(player, Some(Player::Search(_)))
}

/// Waking a thread costs as much as a few hundred moves. A single game never
/// does, so it also works in a process that was forked.
fn each<T: Send>(items: Vec<T>, heavy: bool, work: impl Fn(T) + Sync + Send) {
    let few = if heavy { 1 } else { 256 };
    if items.len() <= few {
        items.into_iter().for_each(work);
    } else {
        items.into_par_iter().with_min_len(few).for_each(work);
    }
}

impl<G: Learn> Batch<G> {
    pub fn new(rules: G::Rules, options: &Options) -> Result<Self> {
        ensure!(options.count > 0, "a batch needs at least one game");
        let slots = (0..options.count)
            .map(|_| Slot {
                game: G::deal(&rules, 0),
                legal: vec![],
                rng: StdRng::seed_from_u64(0),
            })
            .collect();
        let mut batch = Self {
            guide: G::guide(&rules),
            rules,
            slots,
            rival: options.rival,
            endless: options.endless,
        };
        batch.reset(Some(options.seed));
        Ok(batch)
    }
}

impl<G: Learn> Games for Batch<G> {
    fn guide(&self) -> &Guide {
        &self.guide
    }
    fn count(&self) -> usize {
        self.slots.len()
    }
    fn seats(&self) -> usize {
        G::SEATS
    }

    fn reset(&mut self, seed: Option<u64>) {
        if let Some(seed) = seed {
            // One stream hands out the seeds, so batches with neighboring seeds
            // have no game in common.
            let mut seeds = StdRng::seed_from_u64(seed);
            for slot in &mut self.slots {
                slot.rng = StdRng::seed_from_u64(seeds.random());
            }
        }
        let (rules, rival) = (&self.rules, self.rival);
        each(self.slots.iter_mut().collect(), heavy(rival), |slot| {
            slot.deal(rules, rival);
        });
    }

    fn step(&mut self, actions: &[i64]) -> Result<Outcome> {
        let n = self.count();
        ensure!(actions.len() == n, "{n} games need {n} actions");
        let mut moves = Vec::with_capacity(n);
        for (i, (slot, &number)) in self.slots.iter().zip(actions).enumerate() {
            moves.push(if slot.over() {
                None
            } else {
                let name = usize::try_from(number).ok();
                let name = name.and_then(|n| self.guide.actions.get(n));
                let action = slot.find(number).with_context(|| match name {
                    Some(name) => format!("action {number} ({name}) is not legal in game {i}"),
                    None => format!("there is no action {number}, as asked for in game {i}"),
                })?;
                Some(action)
            });
        }
        let mut out = Outcome {
            reward: vec![0.; n * G::SEATS],
            done: vec![false; n],
        };
        let (rules, rival, endless) = (&self.rules, self.rival, self.endless);
        let rewards = rows(&mut out.reward, G::SEATS, n);
        let jobs = self.slots.iter_mut().zip(moves).zip(rewards);
        let jobs = jobs.zip(&mut out.done).collect();
        each(jobs, heavy(rival), |(((slot, action), reward), done)| {
            if let Some(action) = action {
                slot.game.apply(action);
                slot.settle(rival);
                if slot.over() {
                    let mut scores = Vec::with_capacity(G::SEATS);
                    slot.game.scores(&mut scores);
                    for (to, score) in reward.iter_mut().zip(scores) {
                        *to = 2. * score - 1.;
                    }
                }
            }
            *done = slot.over();
            if *done && endless {
                slot.deal(rules, rival);
            }
        });
        Ok(out)
    }

    fn view(&self, seat: Option<usize>) -> View {
        let n = self.count();
        let widths = [width(&self.guide.numbers), width(&self.guide.cards)];
        let options = self.guide.actions.len();
        let mut out = View {
            numbers: vec![0.; n * widths[0]],
            cards: vec![0; n * widths[1]],
            mask: vec![0; n * options],
            seat: vec![0; n],
        };
        let numbers = rows(&mut out.numbers, widths[0], n);
        let cards = rows(&mut out.cards, widths[1], n);
        let masks = rows(&mut out.mask, options, n);
        let jobs = self.slots.iter().zip(numbers).zip(cards).zip(masks);
        let jobs = jobs.zip(&mut out.seat).collect();
        each(jobs, false, |((((slot, numbers), cards), mask), whose)| {
            let actor = slot.game.actor().filter(|_| !slot.over());
            let seat = seat.or(actor).unwrap_or(0);
            let (mut numbers, mut cards) = (Row::new(numbers), Row::new(cards));
            slot.game.observe(seat, &mut numbers, &mut cards);
            debug_assert!(numbers.0.len() + cards.0.len() == 0, "a row is unfinished");
            if actor == Some(seat) {
                for &action in &slot.legal {
                    mask[slot.game.number(action)] = 1;
                }
            }
            *whose = seat as i64;
        });
        out
    }

    fn choose(&mut self, player: Player) -> Vec<i64> {
        let mut out = vec![0; self.count()];
        let jobs = self.slots.iter_mut().zip(&mut out).collect();
        each(jobs, heavy(Some(player)), |(slot, out)| {
            if !slot.over() {
                let action = player.choose(&slot.game, &slot.legal, &mut slot.rng);
                *out = slot.game.number(action) as i64;
            }
        });
        out
    }

    fn search(&mut self, iterations: usize) -> Advice {
        let (n, options) = (self.count(), self.guide.actions.len());
        let mut out = Advice {
            policy: vec![0.; n * options],
            value: vec![0.; n],
        };
        let policies = rows(&mut out.policy, options, n);
        let jobs = self.slots.iter_mut().zip(policies).zip(&mut out.value);
        each(jobs.collect(), true, |((slot, policy), value)| {
            if !slot.over() {
                let (lines, expected) = think(&slot.game, iterations.max(1), &mut slot.rng);
                let total: u32 = lines.iter().map(|l| l.visits).sum();
                for line in lines {
                    let share = line.visits as f32 / total as f32;
                    policy[slot.game.number(line.action)] = share;
                }
                *value = (2. * expected - 1.) as f32;
            }
        });
        out
    }
}

pub struct Options {
    pub count: usize,
    pub seed: u64,
    /// Plays every seat but the first. Without one, the caller plays them all.
    pub rival: Option<Player>,
    /// Deal the next game as soon as one ends. Otherwise finished games wait
    /// for a reset and ignore any action.
    pub endless: bool,
}

pub const GAMES: [&str; 2] = ["maumau", "duel"];

/// A batch by name. `rules` holds the game's own settings, if it has any.
pub fn open(game: &str, rules: Value, options: &Options) -> Result<Box<dyn Games>> {
    let empty = rules.as_object().is_some_and(serde_json::Map::is_empty);
    match game {
        "maumau" => {
            ensure!(empty, "Mau-Mau has no settings");
            crate::classic::maumau::batch(options)
        }
        "duel" => crate::duel::batch(rules, options),
        _ => bail!("no game called {game}, only {}", GAMES.join(" and ")),
    }
}

/// Checks that hold for every game.
#[cfg(test)]
pub(crate) mod checks {
    use super::*;
    use crate::search::instinctive;
    use std::collections::HashSet;

    fn see<G: Learn>(guide: &Guide, game: &G, seat: usize) -> (Vec<f32>, Vec<i32>) {
        let mut numbers = vec![0.; width(&guide.numbers)];
        let mut cards = vec![0; width(&guide.cards)];
        let (mut a, mut b) = (Row::new(&mut numbers), Row::new(&mut cards));
        game.observe(seat, &mut a, &mut b);
        assert_eq!((a.0.len(), b.0.len()), (0, 0), "a row is unfinished");
        (numbers, cards)
    }

    /// Play at random and look at every position from every seat.
    pub fn sound<G: Learn>(rules: &G::Rules, games: u64) {
        let guide = G::guide(rules);
        let known = guide.names.len();
        assert_eq!(guide.features.len(), known * guide.traits.len());
        let names: HashSet<_> = guide.actions.iter().collect();
        assert_eq!(names.len(), guide.actions.len(), "two actions share a name");
        for seed in 0..games {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut game = G::deal(rules, seed);
            while game.actor().is_some() && game.clock() < G::LIMIT {
                for seat in 0..G::SEATS {
                    let seen = see(&guide, &game, seat);
                    assert!(seen.0.iter().all(|x| x.abs() <= 10.));
                    assert!(seen.1.iter().all(|&c| (0..known as i32).contains(&c)));
                    let mut other = game.clone();
                    other.redeal(seat, &mut rng);
                    assert_eq!(seen, see(&guide, &other, seat), "seat {seat} sees too much");
                }
                let mut legal = vec![];
                game.actions(&mut legal);
                let mut used = HashSet::new();
                for &action in &legal {
                    let number = game.number(action);
                    assert!(number < guide.actions.len());
                    assert!(used.insert(number), "{} twice", guide.actions[number]);
                }
                // Half of the time by instinct, to reach positions that matter.
                let pick = if rng.random() {
                    instinctive(&game, &legal, 1., &mut vec![], &mut rng)
                } else {
                    rng.random_range(0..legal.len())
                };
                game.apply(legal[pick]);
            }
        }
    }

    fn options(count: usize, rival: Option<Player>, endless: bool) -> Options {
        Options {
            count,
            seed: 7,
            rival,
            endless,
        }
    }

    /// Batches repeat with a seed, pay out once a game and survive bad moves.
    pub fn runs<G: Learn>(rules: impl Fn() -> G::Rules) {
        let make = |o: &Options| Batch::<G>::new(rules(), o).unwrap();
        let trace = |batch: &mut Batch<G>| {
            let (mut log, mut ends) = (vec![], 0);
            for _ in 0..150 {
                let actions = batch.choose(Player::Random);
                let out = batch.step(&actions).unwrap();
                for (reward, done) in out.reward.chunks(G::SEATS).zip(&out.done) {
                    assert!(*done || reward.iter().all(|r| *r == 0.));
                    assert!(reward.iter().sum::<f32>().abs() < 1e-6 || G::SEATS != 2);
                    ends += usize::from(*done);
                }
                let view = batch.view(None);
                let options = batch.guide.actions.len();
                assert!(view.mask.chunks(options).all(|row| row.contains(&1)));
                log.push((actions, out.reward, view.numbers, view.cards, view.seat));
            }
            assert!(ends > 0, "no game ended");
            log
        };
        for rival in [None, Some(Player::Instinct)] {
            let mut batch = make(&options(40, rival, true));
            let first = trace(&mut batch);
            assert!(rival.is_none() || first.iter().all(|s| s.4.iter().all(|&s| s == 0)));
            batch.reset(Some(7));
            assert!(first == trace(&mut batch), "a seed must repeat itself");
            batch.reset(None);
            assert!(first != trace(&mut batch), "without one, the deals go on");
        }

        let mut batch = make(&options(3, None, true));
        let before = batch.view(None).numbers;
        let mut actions = batch.choose(Player::Random);
        for wrong in [-1, i64::MAX] {
            actions[2] = wrong;
            assert!(batch.step(&actions).is_err());
        }
        assert!(batch.step(&actions[..2]).is_err());
        assert_eq!(
            before,
            batch.view(None).numbers,
            "a bad move changes nothing"
        );

        let mut batch = make(&options(5, Some(Player::Random), false));
        let mut over = vec![false; 5];
        while over.contains(&false) {
            let actions = batch.choose(Player::Instinct);
            let out = batch.step(&actions).unwrap();
            let paid = out.reward.chunks(G::SEATS).map(|r| r[0] != 0.);
            for ((paid, now), before) in paid.zip(&out.done).zip(&over) {
                assert!(!paid || (*now && !before), "a game pays once");
                assert!(*now || !before, "a finished game stays finished");
            }
            over = out.done;
        }
        assert!(batch.view(None).mask.iter().all(|&m| m == 0));

        let mut batch = make(&options(2, None, true));
        let advice = batch.search(64);
        let mask = batch.view(None).mask;
        assert!(
            advice
                .policy
                .iter()
                .zip(mask)
                .all(|(p, m)| m == 1 || *p == 0.)
        );
        assert!((advice.policy.iter().sum::<f32>() - 2.).abs() < 1e-4);
        assert!(advice.value.iter().all(|v| (-1. ..=1.).contains(v)));
    }

    #[test]
    fn unknown_games_players_and_settings_are_refused() {
        let options = options(1, None, true);
        for (game, rules) in [
            ("chess", serde_json::json!({})),
            ("maumau", serde_json::json!({"decks": ["claw"]})),
            ("duel", serde_json::json!({"decks": ["nobody"]})),
            ("duel", serde_json::json!({"deck": ["claw"]})),
        ] {
            assert!(open(game, rules, &options).is_err());
        }
        assert!("0".parse::<Player>().is_err() && "crab".parse::<Player>().is_err());
        assert_eq!("400".parse::<Player>().unwrap(), Player::Search(400));
    }
}
