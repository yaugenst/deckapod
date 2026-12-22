//! Computer against computer, to measure whether a change plays better.
use super::{
    brain::{FEATURES, features},
    cards::Library,
    *,
};
use crate::search::{self, Search, Settings};
use rand::{Rng, SeedableRng, rngs::StdRng};

#[derive(Clone, Copy, Debug)]
pub enum Bot {
    /// Any legal action.
    Random,
    /// The fast rules of thumb that guide the search, without any search.
    Instinct,
    /// Iterations a move, and a copy of the library to judge positions by.
    Search(usize, Settings, &'static Library),
}

impl Bot {
    /// Also returns the chance to win that a searching player expects.
    pub fn choose(self, g: &Duel, rng: &mut StdRng) -> (Action, Option<f64>) {
        let mut actions = vec![];
        g.actions(&mut actions);
        match self {
            _ if actions.len() == 1 => (actions[0], None),
            Self::Random => (actions[rng.random_range(0..actions.len())], None),
            Self::Instinct => {
                let mut odds = vec![];
                search::Game::instinct(g, &actions, &mut odds);
                let best = (0..actions.len())
                    .max_by(|&a, &b| odds[a].total_cmp(&odds[b]))
                    .unwrap();
                (actions[best], None)
            }
            Self::Search(n, settings, judge) => {
                let mut g = *g;
                g.lib = judge;
                let (action, value) = think(&g, n, rng.random(), settings);
                (action, Some(value))
            }
        }
    }
}

/// The most trusted action after a number of iterations, and its value.
pub fn think(g: &Duel, iterations: usize, seed: u64, settings: Settings) -> (Action, f64) {
    let seat = g.actor().expect("a match in progress");
    let mut search = Search::new(*g, usize::from(seat), seed, settings);
    search.run(iterations);
    let lines = search.lines();
    let best = lines.first().expect("a legal action");
    (best.action, best.value)
}

pub struct Record {
    pub outcome: Outcome,
    pub turns: u16,
    pub actions: usize,
    /// Features at the start of each turn, for fitting the estimate.
    pub samples: Vec<[f32; FEATURES]>,
    /// Expected chance to win and who expected it, once per turn.
    pub forecasts: Vec<(u8, f64)>,
}

pub fn play(
    lib: &'static Library,
    decks: [usize; 2],
    first: u8,
    seed: u64,
    bots: [Bot; 2],
) -> Record {
    let mut g = Duel::new(lib, decks, first, seed);
    let mut rng = StdRng::seed_from_u64(seed ^ 0x5eed);
    let (mut turn, mut actions, mut samples) = (0, 0, vec![]);
    let (mut asked, mut forecasts) = (0, vec![]);
    while let Some(seat) = g.actor() {
        if g.turn != turn {
            turn = g.turn;
            samples.push(features(&g));
        }
        let (action, value) = bots[usize::from(seat)].choose(&g, &mut rng);
        if let Some(value) = value.filter(|_| asked != g.turn) {
            asked = g.turn;
            forecasts.push((seat, value));
        }
        g.apply(action, &mut ());
        actions += 1;
    }
    Record {
        outcome: g.outcome,
        turns: g.turn,
        actions,
        samples,
        forecasts,
    }
}
