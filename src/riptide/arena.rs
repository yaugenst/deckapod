//! Computer against computer, to measure whether a change plays better.
use super::{
    brain::{FEATURES, features},
    *,
};
use crate::search::{self, Line, Search, Settings};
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
    pub fn choose(self, g: &Riptide, rng: &mut StdRng) -> Action {
        let mut actions = vec![];
        g.actions(&mut actions);
        match self {
            _ if actions.len() == 1 => actions[0],
            Self::Random => actions[rng.random_range(0..actions.len())],
            Self::Instinct => {
                let mut odds = vec![];
                search::Game::instinct(g, &actions, &mut odds);
                let best = (0..actions.len()).max_by(|&a, &b| odds[a].total_cmp(&odds[b]));
                actions[best.unwrap_or_default()]
            }
            Self::Search(n, settings, judge) => {
                let g = Riptide { lib: judge, ..*g };
                think(&g, n, rng.random(), settings)[0].action
            }
        }
    }
}

/// The actions it tried, the most trusted first.
pub fn think(g: &Riptide, iterations: usize, seed: u64, settings: Settings) -> Vec<Line<Action>> {
    let seat = g.actor().expect("a match in progress");
    let mut search = Search::new(*g, seat.into(), seed, settings);
    search.run(iterations);
    search.lines()
}

pub struct Record {
    pub outcome: Outcome,
    pub turns: u16,
    pub decisions: usize,
    /// Features at the start of each turn, for fitting the estimate.
    pub samples: Vec<[f32; FEATURES]>,
}

pub fn play(
    lib: &'static Library,
    decks: [usize; 2],
    first: u8,
    seed: u64,
    bots: [Bot; 2],
) -> Record {
    let mut g = Riptide::new(lib, decks.map(|d| &*lib.decks[d].cards), first, seed);
    let mut rng = StdRng::seed_from_u64(seed ^ 0x5eed);
    let (mut turn, mut decisions, mut samples) = (0, 0, vec![]);
    while let Some(seat) = g.actor() {
        if g.turn != turn {
            turn = g.turn;
            samples.push(features(&g));
        }
        let action = bots[usize::from(seat)].choose(&g, &mut rng);
        g.apply(action, &mut ());
        decisions += 1;
    }
    Record {
        outcome: g.outcome,
        turns: g.turn,
        decisions,
        samples,
    }
}
