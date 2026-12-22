//! What experiments with two-player games share: scoring many matches between
//! two computer players, and fitting a judgment to how matches ended.
use rayon::prelude::*;
use serde_json::{Map, Value, json};

/// One finished match.
pub struct Bout {
    pub decks: [usize; 2],
    pub first: u8,
    /// None for a draw.
    pub winner: Option<u8>,
    pub turns: u16,
    pub decisions: usize,
}
impl Bout {
    pub fn points(&self, seat: u8) -> f64 {
        self.winner.map_or(0.5, |w| f64::from(u8::from(w == seat)))
    }
}

/// The score of the first player. Each deal is played twice with the players
/// swapped, so neither gains from a better deck, hand or seat. The two results
/// count as one observation.
pub fn report(decks: &[&str], pairs: &[[Bout; 2]]) -> Value {
    let n = decks.len();
    let mut table = vec![vec![(0., 0u32); n]; n];
    let (mut lead, mut turns, mut decisions) = (0., 0u64, 0);
    for bout in pairs.iter().flatten() {
        lead += bout.points(bout.first);
        turns += u64::from(bout.turns);
        decisions += bout.decisions;
        for seat in [0, 1u8] {
            let [us, them] = [seat, 1 - seat].map(|s| bout.decks[usize::from(s)]);
            table[us][them].0 += bout.points(seat);
            table[us][them].1 += 1;
        }
    }
    let scores: Vec<_> = (pairs.iter())
        .map(|[a, b]| (a.points(0) + b.points(1)) / 2.)
        .collect();
    let count = scores.len() as f64;
    let mean = scores.iter().sum::<f64>() / count;
    let var = scores.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (count - 1.).max(1.);
    let played = 2. * count;
    let decks: Map<_, _> = (decks.iter().zip(&table).enumerate())
        .map(|(us, (key, row))| {
            let share = |won: f64, n: u32| (won / f64::from(n.max(1)) * 1000.).round() / 1000.;
            let others = row.iter().enumerate().filter(|&(them, _)| them != us);
            let (won, n) = others.fold((0., 0), |(w, n), (_, c)| (w + c.0, n + c.1));
            let against: Vec<_> = row.iter().map(|&(won, n)| share(won, n)).collect();
            let row = json!({"overall": share(won, n), "against": against});
            ((*key).to_owned(), row)
        })
        .collect();
    json!({
        "games": played, "score": mean, "margin": 1.96 * (var / count).sqrt(),
        "first_player": lead / played, "turns": turns as f64 / played,
        "decisions": decisions as f64 / played, "decks": decks,
    })
}

/// A position's features, how the match ended for the first seat from 0 to 1,
/// and whether to hold it out. Hold out whole games, because positions from one
/// game are correlated.
pub type Row<const N: usize> = ([f32; N], f64, bool);

/// Logistic regression. Returns the weights, and the loss on what was held out
/// before and after.
pub fn fit<const N: usize>(rows: &[Row<N>], prior: [f64; N]) -> ([f64; N], f64, f64) {
    let loss = |w: &[f64; N]| {
        let (mut sum, mut n) = (0., 0.);
        for (x, y, _) in rows.iter().filter(|r| r.2) {
            let z: f64 = x.iter().zip(w).map(|(x, w)| f64::from(*x) * w).sum();
            sum += (1. + (-z).exp()).ln() + (1. - y) * z;
            n += 1.;
        }
        sum / n
    };
    let mut w = prior;
    // Newton's method. Many features move together, such as attack and health on
    // the board, and plain gradient descent diverges on them.
    let train: Vec<_> = rows.iter().filter(|r| !r.2).collect();
    for _ in 0..12 {
        let (mut hess, mut grad) = train
            .par_chunks(4096)
            .map(|chunk| {
                let (mut h, mut g) = ([[0.; N]; N], [0.; N]);
                for (x, y, _) in chunk {
                    let x = x.map(f64::from);
                    let z: f64 = x.iter().zip(&w).map(|(x, w)| x * w).sum();
                    let p = 1. / (1. + (-z).exp());
                    for i in 0..N {
                        g[i] += (p - y) * x[i];
                        for j in 0..N {
                            h[i][j] += p * (1. - p) * x[i] * x[j];
                        }
                    }
                }
                (h, g)
            })
            .reduce(
                || ([[0.; N]; N], [0.; N]),
                |mut a, b| {
                    for i in 0..N {
                        a.1[i] += b.1[i];
                        for j in 0..N {
                            a.0[i][j] += b.0[i][j];
                        }
                    }
                    a
                },
            );
        // A light pull towards the old weights settles what the games never show.
        for i in 0..N {
            hess[i][i] += 5.;
            grad[i] += 5. * (w[i] - prior[i]);
        }
        let step = solve(hess, grad);
        for (w, step) in w.iter_mut().zip(step) {
            *w -= step;
        }
    }
    (w, loss(&prior), loss(&w))
}

/// Solve `a * x = b` for a positive definite matrix by elimination.
pub fn solve<const N: usize>(mut a: [[f64; N]; N], mut b: [f64; N]) -> [f64; N] {
    for i in 0..N {
        let (row, right) = (a[i], b[i]);
        for j in (0..N).filter(|&j| j != i) {
            let factor = a[j][i] / row[i];
            for (x, y) in a[j].iter_mut().zip(&row) {
                *x -= factor * y;
            }
            b[j] -= factor * right;
        }
    }
    std::array::from_fn(|i| b[i] / a[i][i])
}
