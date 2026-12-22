//! Computer against computer, to measure whether a change plays better.
use super::{
    brain::{FEATURES, features},
    cards::Library,
    style::Taste,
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
    /// Iterations a move, a copy of the library to judge positions by, and a
    /// style of play.
    Search(usize, Settings, &'static Library, Taste),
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
            Self::Search(n, settings, judge, taste) => {
                let mut g = *g;
                g.lib = judge;
                g.tastes[usize::from(g.side)] = taste;
                let best = think(&g, n, rng.random(), settings)[0];
                (best.action, Some(best.value))
            }
        }
    }
}

/// The actions it tried, the most trusted first.
pub fn think(g: &Duel, iterations: usize, seed: u64, settings: Settings) -> Vec<Line<Action>> {
    let seat = g.actor().expect("a match in progress");
    let mut search = Search::new(*g, usize::from(seat), seed, settings);
    search.run(iterations);
    search.lines()
}

pub struct Record {
    pub outcome: Outcome,
    pub turns: u16,
    pub actions: usize,
    /// Features at the start of each turn, for fitting the estimate.
    pub samples: Vec<[f32; FEATURES]>,
    /// Expected chance to win and who expected it, once per turn.
    pub forecasts: Vec<(u8, f64)>,
    pub habits: [Habits; 2],
}

/// What a player did with its turns, to see whether a style shows.
#[derive(Clone, Copy, Default)]
pub struct Habits {
    pub attacks: u32,
    /// Attacks that went for the hero.
    pub face: u32,
    pub plays: u32,
    pub cost: u32,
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
    let mut habits = [Habits::default(); 2];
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
        let habit = &mut habits[usize::from(seat)];
        match action {
            Action::Attack(_, to) => {
                habit.attacks += 1;
                habit.face += u32::from(matches!(to, Who::Hero(_)));
            }
            Action::Play(i, ..) => {
                habit.plays += 1;
                let card = g.player(seat).hand[usize::from(i)].def;
                habit.cost += u32::from(g.lib[card].cost);
            }
            _ => {}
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
        habits,
    }
}
