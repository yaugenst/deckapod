//! Computer against computer, to measure whether a change plays better.
use super::{
    brain::{self, FEATURES},
    cards::Library,
    *,
};
use crate::search::{self, Settings};
use rand::{Rng, SeedableRng, rngs::StdRng};

#[derive(Clone, Copy, Debug)]
pub enum Bot {
    /// Any legal action.
    Random,
    /// The fast rules of thumb that guide the search, without any search.
    Instinct,
    Search(usize, Settings),
}

impl Bot {
    pub fn choose(self, g: &Duel, rng: &mut StdRng) -> Action {
        let mut actions = vec![];
        g.actions(&mut actions);
        match self {
            _ if actions.len() == 1 => actions[0],
            Self::Random => actions[rng.random_range(0..actions.len())],
            Self::Instinct => {
                let mut odds = vec![];
                search::Game::instinct(g, &actions, &mut odds);
                let best = (0..actions.len())
                    .max_by(|&a, &b| odds[a].total_cmp(&odds[b]))
                    .unwrap();
                actions[best]
            }
            Self::Search(n, settings) => brain::choose(g, n, rng.random(), settings).unwrap(),
        }
    }
}

pub struct Record {
    pub outcome: Outcome,
    pub turns: u16,
    pub actions: usize,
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
    let mut g = Duel::new(lib, decks, first, seed);
    let mut rng = StdRng::seed_from_u64(seed ^ 0x5eed);
    let (mut turn, mut actions, mut samples) = (0, 0, vec![]);
    while let Some(seat) = g.actor() {
        if g.turn != turn {
            turn = g.turn;
            samples.push(brain::features(&g));
        }
        let action = bots[usize::from(seat)].choose(&g, &mut rng);
        g.apply(action, &mut ());
        actions += 1;
    }
    Record {
        outcome: g.outcome,
        turns: g.turn,
        actions,
        samples,
    }
}
