//! Choosing a move in a game with hidden cards. Nothing here knows any rules.
//!
//! Each iteration redeals everything the deciding seat cannot see, then walks
//! one shared tree of moves (information set Monte Carlo tree search). A move
//! is credited only when it was legal in that deal, so the tree averages over
//! the hands an opponent could hold instead of peeking at the real one.
use rand::{Rng, SeedableRng, rngs::StdRng};

pub trait Game: Clone {
    type Action: Copy;
    /// The seat that must decide, or None once the game has ended. It need not
    /// alternate: a solo game always answers 0, and a player who may respond
    /// during someone else's turn is simply the actor at that moment.
    fn actor(&self) -> Option<usize>;
    fn actions(&self, out: &mut Vec<Self::Action>);
    /// Apply an action taken from `actions` on this exact position.
    fn apply(&mut self, action: Self::Action);
    /// Identifies a move by its visible meaning, equal across different deals.
    fn key(&self, action: Self::Action) -> u64;
    /// Replace all information hidden from `seat` with a consistent guess. The
    /// result may depend only on what the seat can see, and on `rng`.
    fn redeal(&mut self, seat: usize, rng: &mut StdRng);
    /// Rough log-odds that each action is worth trying, in the same order.
    fn instinct(&self, actions: &[Self::Action], out: &mut Vec<f32>);
    /// Counts turns or rounds. Bounds each playout.
    fn clock(&self) -> u32;
    /// Push one score per seat, each from 0 (lost) to 1 (won): exact when the
    /// game has ended, else an estimate.
    fn scores(&self, out: &mut Vec<f32>);
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Weight of untested moves against moves that have scored well.
    pub explore: f32,
    /// How many turns to play out by instinct before estimating the result.
    pub horizon: u32,
    /// How strictly playouts follow instinct. Zero plays at random.
    pub focus: f32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            explore: 1.2,
            horizon: 6,
            focus: 1.,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Line<A> {
    pub action: A,
    pub visits: u32,
    /// Mean result for the deciding seat, from 0 to 1. Meaningless without visits.
    pub value: f64,
}

struct Node {
    key: u64,
    child: u32,
    sibling: u32,
    seat: u8,
    visits: u32,
    /// Times this move was legal when its parent was visited.
    offered: u32,
    total: f64,
}

const NONE: u32 = 0; // The root is never anyone's child.

/// Search can continue in slices, so a browser can watch the clock.
pub struct Search<G: Game> {
    root: G,
    seat: usize,
    settings: Settings,
    /// Commit to these first moves and learn only what they are worth.
    plan: Vec<u64>,
    nodes: Vec<Node>,
    rng: StdRng,
    /// Separate from `rng`, so searches with one seed meet the same deals.
    deals: StdRng,
    path: Vec<u32>,
    actions: Vec<G::Action>,
    odds: Vec<f32>,
    children: Vec<u32>,
    scores: Vec<f32>,
}

fn softmax(odds: &mut [f32]) {
    let top = odds.iter().copied().fold(f32::MIN, f32::max);
    let mut sum = 0.;
    for x in odds.iter_mut() {
        *x = (*x - top).exp();
        sum += *x;
    }
    for x in odds {
        *x /= sum;
    }
}

/// Follow instinct with some variety. Used for playouts and quick opponents.
pub fn instinctive<G: Game>(
    game: &G,
    actions: &[G::Action],
    focus: f32,
    odds: &mut Vec<f32>,
    rng: &mut StdRng,
) -> usize {
    odds.clear();
    game.instinct(actions, odds);
    for x in odds.iter_mut() {
        *x *= focus;
    }
    softmax(odds);
    let mut left: f32 = rng.random();
    for (i, p) in odds.iter().enumerate() {
        left -= p;
        if left <= 0. {
            return i;
        }
    }
    0
}

impl<G: Game> Search<G> {
    pub fn new(root: G, seat: usize, seed: u64, settings: Settings) -> Self {
        Self {
            root,
            seat,
            settings,
            plan: vec![],
            nodes: vec![Node {
                key: 0,
                child: NONE,
                sibling: NONE,
                seat: seat as u8,
                visits: 0,
                offered: 0,
                total: 0.,
            }],
            rng: StdRng::seed_from_u64(seed),
            deals: StdRng::seed_from_u64(!seed),
            path: vec![],
            actions: vec![],
            odds: vec![],
            children: vec![],
            scores: vec![],
        }
    }

    /// Judge a single first move. Comparing two moves this way is fairer than
    /// reading `lines`, where a move that looked bad was barely explored. Give
    /// both the same seed and they are judged on the same hidden cards.
    pub fn committed(
        root: G,
        seat: usize,
        seed: u64,
        settings: Settings,
        first: G::Action,
    ) -> Self {
        let plan = vec![root.key(first)];
        Self::planned(root, seat, seed, settings, plan)
    }
    /// The same for several moves in a row, by their keys. Nothing hidden may
    /// come out between them, or they might not be legal in every deal.
    pub fn planned(root: G, seat: usize, seed: u64, settings: Settings, plan: Vec<u64>) -> Self {
        Self {
            plan,
            ..Self::new(root, seat, seed, settings)
        }
    }

    pub fn run(&mut self, iterations: usize) {
        for _ in 0..iterations {
            self.iterate();
        }
    }

    fn find(&self, parent: u32, key: u64) -> u32 {
        let mut i = self.nodes[parent as usize].child;
        while i != NONE && self.nodes[i as usize].key != key {
            i = self.nodes[i as usize].sibling;
        }
        i
    }

    fn iterate(&mut self) {
        let mut game = self.root.clone();
        game.redeal(self.seat, &mut self.deals);
        let mut at = 0;
        self.path.clear();
        self.path.push(at);
        while let Some(seat) = game.actor() {
            self.actions.clear();
            game.actions(&mut self.actions);
            if let Some(&only) = self.plan.get(self.path.len() - 1) {
                self.actions.retain(|&a| game.key(a) == only);
            }
            let (choice, key, fresh) = self.select(&game, at);
            game.apply(self.actions[choice]);
            let mut next = self.find(at, key);
            if next == NONE {
                next = self.nodes.len() as u32;
                let parent = &mut self.nodes[at as usize];
                let sibling = std::mem::replace(&mut parent.child, next);
                self.nodes.push(Node {
                    key,
                    child: NONE,
                    sibling,
                    seat: seat as u8,
                    visits: 0,
                    offered: 1,
                    total: 0.,
                });
            }
            at = next;
            self.path.push(at);
            if fresh && self.path.len() > self.plan.len() {
                break;
            }
        }
        let end = game.clock() + self.settings.horizon;
        while game.actor().is_some() && game.clock() < end {
            self.actions.clear();
            game.actions(&mut self.actions);
            let i = instinctive(
                &game,
                &self.actions,
                self.settings.focus,
                &mut self.odds,
                &mut self.rng,
            );
            game.apply(self.actions[i]);
        }
        self.scores.clear();
        game.scores(&mut self.scores);
        for &i in &self.path {
            let node = &mut self.nodes[i as usize];
            node.visits += 1;
            node.total += f64::from(self.scores[usize::from(node.seat)]);
        }
    }

    // Balance results so far against instinct and how rarely a move was tried.
    fn select(&mut self, game: &G, at: u32) -> (usize, u64, bool) {
        self.odds.clear();
        game.instinct(&self.actions, &mut self.odds);
        softmax(&mut self.odds);
        self.children.clear();
        let (mut visits, mut total) = (0, 0.);
        for &action in &self.actions {
            let child = self.find(at, game.key(action));
            self.children.push(child);
            if child != NONE {
                let c = &mut self.nodes[child as usize];
                c.offered += 1;
                visits += c.visits;
                total += c.total;
            }
        }
        // Expect an untested move to do slightly worse than the tested ones.
        let guess = if visits == 0 {
            0.5
        } else {
            (total / f64::from(visits)) as f32 - 0.05
        };
        let parent = self.nodes[at as usize].visits.max(1);
        let mut best = (f32::MIN, 0);
        for (i, &child) in self.children.iter().enumerate() {
            let (value, visits, offered) = if child == NONE {
                (guess, 0., parent)
            } else {
                let c = &self.nodes[child as usize];
                let visits = c.visits.max(1) as f32;
                (c.total as f32 / visits, visits, c.offered)
            };
            let curiosity = self.odds[i] * (offered as f32).sqrt() / (1. + visits);
            let score = value + self.settings.explore * curiosity;
            if score > best.0 {
                best = (score, i);
            }
        }
        let i = best.1;
        (i, game.key(self.actions[i]), self.children[i] == NONE)
    }

    pub fn iterations(&self) -> u32 {
        self.nodes[0].visits
    }

    /// Mean result over all iterations for the deciding seat, from 0 to 1. For
    /// a committed search this is what its move is worth.
    pub fn value(&self) -> f64 {
        let root = &self.nodes[0];
        root.total / f64::from(root.visits.max(1))
    }

    /// The moves available now, most trusted first.
    pub fn lines(&self) -> Vec<Line<G::Action>> {
        let mut actions = vec![];
        self.root.actions(&mut actions);
        let mut seen = vec![];
        let mut lines = vec![];
        for action in actions {
            let key = self.root.key(action);
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let child = self.find(0, key);
            let (visits, total) = if child == NONE {
                (0, 0.)
            } else {
                let c = &self.nodes[child as usize];
                (c.visits, c.total)
            };
            lines.push(Line {
                action,
                visits,
                value: total / f64::from(visits.max(1)),
            });
        }
        lines.sort_by(|a, b| b.visits.cmp(&a.visits).then(b.value.total_cmp(&a.value)));
        lines
    }

    pub fn best(&self) -> Option<G::Action> {
        self.lines().first().map(|l| l.action)
    }

    /// The most trusted moves in a row, for as long as `follow` agrees with the
    /// position and they were tried often enough to be trusted. At least one.
    pub fn line(&self, follow: impl Fn(&G) -> bool) -> Vec<G::Action> {
        let mut game = self.root.clone();
        let (mut at, mut line, mut actions) = (0, vec![], vec![]);
        loop {
            actions.clear();
            game.actions(&mut actions);
            let tried = actions.iter().map(|&a| (self.find(at, game.key(a)), a));
            let best = (tried.filter(|&(child, _)| child != NONE))
                .max_by_key(|&(child, _)| self.nodes[child as usize].visits);
            let Some((child, action)) = best else { break };
            if !line.is_empty() && self.nodes[child as usize].visits < self.nodes[0].visits / 8 {
                break;
            }
            line.push(action);
            game.apply(action);
            at = child;
            if game.actor() != Some(self.seat) || !follow(&game) {
                break;
            }
        }
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One player hides a coin. The other can call it, or take a sure thing.
    #[derive(Clone)]
    struct Coin {
        heads: bool,
        prize: Option<f32>,
        sure: f32,
    }
    impl Game for Coin {
        type Action = u8;
        fn actor(&self) -> Option<usize> {
            self.prize.is_none().then_some(0)
        }
        fn actions(&self, out: &mut Vec<u8>) {
            out.extend([0, 1, 2]);
        }
        fn apply(&mut self, action: u8) {
            self.prize = Some(match action {
                2 => self.sure,
                call => f32::from(u8::from(self.heads == (call == 0))),
            });
        }
        fn key(&self, action: u8) -> u64 {
            action.into()
        }
        fn redeal(&mut self, _: usize, rng: &mut StdRng) {
            self.heads = rng.random();
        }
        fn instinct(&self, actions: &[u8], out: &mut Vec<f32>) {
            out.extend(actions.iter().map(|_| 0.));
        }
        fn clock(&self) -> u32 {
            0
        }
        fn scores(&self, out: &mut Vec<f32>) {
            out.push(self.prize.unwrap());
        }
    }

    #[test]
    fn hidden_information_is_averaged_and_never_read() {
        for (heads, sure, expected) in [(true, 0.6, true), (false, 0.6, true), (true, 0.4, false)] {
            let game = Coin {
                heads,
                prize: None,
                sure,
            };
            let mut search = Search::new(game, 0, 7, Settings::default());
            search.run(4000);
            assert_eq!(search.best() == Some(2), expected);
            let call = search.lines().iter().find(|l| l.action == 0).unwrap().value;
            assert!(
                (0.3..0.7).contains(&call),
                "A peeking search would be certain: {call}"
            );
        }
    }
}
