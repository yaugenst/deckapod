//! Compares choices on the same luck. Each deal draws everything unknown once,
//! then every choice is played out on it by instinct: a choice in a fight to the
//! end of that fight, any other to the end of the run. Differences between
//! choices are then not down to better cards.
use super::{brain::instinct, *};
use rand::{SeedableRng, rngs::StdRng};

/// How closely playouts follow instinct.
const FOCUS: f32 = 3.;

pub struct Weighed {
    pub action: Action,
    /// For each deal, how well it went.
    worth: Vec<f32>,
    /// The part of that to show: health left after the fight, or rooms seen.
    shown: f64,
    /// Fights survived, or runs won.
    won: u32,
}

pub struct Weighing {
    pub run: Dive,
    pub moves: Vec<Weighed>,
    seed: u64,
    actions: Vec<Action>,
    odds: Vec<f32>,
}

/// One choice next to the best one.
pub struct Verdict {
    pub action: Action,
    /// In a fight, the health you leave it with. Between fights, the rooms you
    /// get to see. On average.
    pub value: f64,
    /// How often the fight was survived, or the run won.
    pub wins: f64,
    /// Given away against the best choice, and the 95% margin of that.
    pub cost: f64,
    pub margin: f64,
}

/// Health you leave a fight with. Not to leave it is worse than having none.
fn condition(run: &Dive) -> f32 {
    if run.phase == Phase::Lost {
        return -GRAVE;
    }
    let extra = f32::from(run.you.limit) + f32::from(run.pearls) * 0.05;
    f32::from(run.you.health) + extra
}
const GRAVE: f32 = 20.;
/// Rooms seen, and a few more for beating the crab.
fn progress(run: &Dive) -> f32 {
    let (rooms, _) = run.progress();
    if run.phase == Phase::Won {
        f32::from(rooms) + BONUS
    } else {
        // Dying in a room is not the same as leaving it.
        f32::from(rooms) - 0.5
    }
}
pub const BONUS: f32 = 6.;

impl Weighing {
    pub fn new(run: Dive, seed: u64) -> Self {
        let mut actions = vec![];
        run.options(&mut actions);
        let moves = (actions.iter())
            .map(|&action| Weighed {
                action,
                worth: vec![],
                shown: 0.,
                won: 0,
            })
            .collect();
        Self {
            run,
            moves,
            seed,
            actions,
            odds: vec![],
        }
    }
    pub fn deals(&self) -> usize {
        self.moves.first().map_or(0, |m| m.worth.len())
    }
    /// Play every choice out on this many more deals.
    pub fn run(&mut self, deals: usize) {
        for _ in 0..deals {
            let luck = mix(self.seed ^ mix(self.deals() as u64 + 1));
            for i in 0..self.moves.len() {
                let (worth, shown, won) = self.play_out(self.moves[i].action, luck);
                let m = &mut self.moves[i];
                m.worth.push(worth);
                m.shown += f64::from(shown);
                m.won += u32::from(won);
            }
        }
    }
    fn play_out(&mut self, first: Action, luck: u64) -> (f32, f32, bool) {
        let bout = self.run.fighting();
        let mut run = self.run;
        run.reseed(luck);
        let mut rng = StdRng::seed_from_u64(luck);
        run.apply(first, &mut ());
        while !run.over() && (run.fighting() || !bout) {
            let action = instinct(&run, &mut self.actions, &mut self.odds, FOCUS, &mut rng);
            run.apply(action, &mut ());
        }
        if bout {
            let health = f32::from(run.you.health);
            return (condition(&run), health, run.phase != Phase::Lost);
        }
        let rooms = f32::from(run.rooms);
        (progress(&run), rooms, run.phase == Phase::Won)
    }
    pub fn mean(&self, i: usize) -> f64 {
        let worth = &self.moves[i].worth;
        worth.iter().map(|&x| f64::from(x)).sum::<f64>() / worth.len().max(1) as f64
    }

    /// The best choice for about this many playouts. Choices that fall behind
    /// drop out, so the close ones get most of them.
    pub fn decide(mut self, playouts: usize) -> Action {
        // Instinct breaks ties, and there are many when little is known.
        let mut odds = vec![];
        let actions: Vec<_> = self.moves.iter().map(|m| m.action).collect();
        self.run.hunch(&actions, &mut odds);
        let mut lean: Vec<_> = odds
            .iter()
            .map(|&o| f64::from(o.clamp(-4., 4.)) * 0.03)
            .collect();
        let rounds = (self.moves.len() as f64).log2().ceil().max(1.) as usize;
        while self.moves.len() > 1 {
            let deals = (playouts / rounds / self.moves.len()).max(1);
            self.run(deals);
            let mut order: Vec<_> = (0..self.moves.len())
                .map(|i| (self.mean(i) + lean[i], i))
                .collect();
            order.sort_by(|a, b| b.0.total_cmp(&a.0));
            order.truncate(self.moves.len().div_ceil(2));
            let keep: Vec<_> = order.into_iter().map(|o| o.1).collect();
            let mut i = 0;
            self.moves.retain(|_| {
                i += 1;
                keep.contains(&(i - 1))
            });
            i = 0;
            lean.retain(|_| {
                i += 1;
                keep.contains(&(i - 1))
            });
        }
        self.moves[0].action
    }

    /// Best first.
    pub fn verdicts(&self) -> Vec<Verdict> {
        let n = self.deals().max(1) as f64;
        let mut order: Vec<_> = (0..self.moves.len()).collect();
        order.sort_by(|&a, &b| self.mean(b).total_cmp(&self.mean(a)));
        let top = &self.moves[order[0]].worth;
        (order.iter())
            .map(|&i| {
                let m = &self.moves[i];
                let gaps = || top.iter().zip(&m.worth).map(|(a, b)| f64::from(a - b));
                let cost = gaps().sum::<f64>() / n;
                let var = gaps().map(|g| (g - cost).powi(2)).sum::<f64>() / (n - 1.).max(1.);
                Verdict {
                    action: m.action,
                    value: m.shown / n,
                    wins: f64::from(m.won) / n,
                    cost,
                    margin: 1.96 * (var / n).sqrt(),
                }
            })
            .collect()
    }
}

/// The diver's choice between fights: instinct, or this many playouts.
pub fn choose(run: &Dive, playouts: usize, seed: u64) -> Action {
    let weighing = Weighing::new(*run, seed);
    if weighing.moves.len() == 1 {
        return weighing.moves[0].action;
    }
    weighing.decide(playouts)
}
