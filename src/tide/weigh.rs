//! Compares moves on the same luck. Each deal shuffles the deck and rolls the
//! dice once, then every move is played out on it by instinct up to the next
//! stall. Differences between moves are then not down to better cards.
use super::{
    brain::{Mind, settings},
    *,
};
use crate::search::{Game, instinctive};
use rand::{SeedableRng, rngs::StdRng};

pub struct Weighed {
    pub action: Action,
    /// For each deal, the share of all tides this run should beat in the end.
    worth: Vec<f32>,
    /// How many deals beat the tide at hand.
    beaten: u32,
}

pub struct Weighing {
    pub run: Run,
    pub moves: Vec<Weighed>,
    seed: u64,
    actions: Vec<Action>,
    odds: Vec<f32>,
}

/// One move next to the best one.
pub struct Verdict {
    pub action: Action,
    /// Tides beaten in the end, on average.
    pub tides: f64,
    /// How often the tide at hand is beaten.
    pub beats: f64,
    /// Tides given away against the best move, and the 95% margin of that.
    pub cost: f64,
    pub margin: f64,
}

impl Weighing {
    /// The moves the computer would think of, and `also` if it has not.
    pub fn new(run: Run, also: Option<Action>, seed: u64) -> Self {
        let mind = also.map_or_else(|| Mind::new(run), |a| Mind::considering(run, a));
        let mut actions = vec![];
        mind.actions(&mut actions);
        let moves = (actions.iter())
            .map(|&action| Weighed {
                action,
                worth: vec![],
                beaten: 0,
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

    /// Play every move out on this many more deals.
    pub fn run(&mut self, deals: usize) {
        for _ in 0..deals {
            let luck = mix(self.seed ^ mix(self.deals() as u64 + 1));
            for i in 0..self.moves.len() {
                let (worth, beaten) = self.play_out(self.moves[i].action, luck);
                self.moves[i].worth.push(worth);
                self.moves[i].beaten += u32::from(beaten);
            }
        }
    }

    fn play_out(&mut self, first: Action, luck: u64) -> (f32, bool) {
        let mut run = self.run;
        run.reseed(luck);
        let mut mind = Mind::new(run);
        let mut rng = StdRng::seed_from_u64(luck);
        mind.apply(first);
        // The stall after the tide at hand, or the one now coming in.
        while mind.actor().is_some() && (mind.run.tide == run.tide) {
            self.actions.clear();
            mind.actions(&mut self.actions);
            let focus = settings().focus;
            let i = instinctive(&mind, &self.actions, focus, &mut self.odds, &mut rng);
            mind.apply(self.actions[i]);
        }
        (mind.run.outlook(), mind.run.tide > run.tide)
    }

    fn mean(&self, i: usize) -> f64 {
        let worth = &self.moves[i].worth;
        worth.iter().map(|&x| f64::from(x)).sum::<f64>() / worth.len().max(1) as f64
    }

    /// The best move for about this many playouts. Moves that fall behind drop
    /// out, so the close ones get most of them.
    pub fn decide(mut self, playouts: usize) -> Action {
        let rounds = (self.moves.len() as f64).log2().ceil().max(1.) as usize;
        while self.moves.len() > 1 {
            let deals = (playouts / rounds / self.moves.len()).max(1);
            self.run(deals);
            let mut order: Vec<_> = (0..self.moves.len()).map(|i| (self.mean(i), i)).collect();
            order.sort_by(|a, b| b.0.total_cmp(&a.0));
            order.truncate(self.moves.len().div_ceil(2));
            let mut keep: Vec<_> = order.into_iter().map(|o| o.1).collect();
            keep.sort_unstable();
            let mut i = 0;
            self.moves.retain(|_| {
                i += 1;
                keep.contains(&(i - 1))
            });
        }
        self.moves[0].action
    }

    /// Best first.
    pub fn verdicts(&self) -> Vec<Verdict> {
        let n = self.deals().max(1) as f64;
        let all = f64::from(self.run.lib.tides());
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
                    tides: all * self.mean(i),
                    beats: f64::from(m.beaten) / n,
                    cost: all * cost,
                    margin: all * 1.96 * (var / n).sqrt(),
                }
            })
            .collect()
    }
}
