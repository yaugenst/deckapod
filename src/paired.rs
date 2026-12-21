//! Common-random-numbers experiments. No card types, turns or players here.
//!
//! The experiment supplies a hidden deal and a way to evaluate a candidate.
//! Keep all random streams inside the deal. Every candidate receives an
//! independent clone so its choices cannot change the next candidate's draw.
use anyhow::{Result, ensure};
#[cfg(not(target_arch = "wasm32"))]
use rayon::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug)]
pub struct Sample<T> {
    /// Larger is better. Units are chosen by the experiment.
    pub score: f64,
    pub detail: T,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Difference {
    pub gap: f64,
    /// Approximate 95% paired sampling margin. Excludes model bias.
    pub margin: f64,
    pub changes: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct Moments {
    count: usize,
    changes: usize,
    gap: f64,
    m2: f64,
}

impl Moments {
    pub fn add(&mut self, d: f64) {
        self.changes += usize::from(d != 0.);
        self.count += 1;
        let delta = d - self.gap;
        self.gap += delta / self.count as f64;
        self.m2 += delta * (d - self.gap);
    }
    pub fn result(self) -> Difference {
        let n = self.count as f64;
        let margin = 1.96 * (self.m2 / (n * (n - 1.).max(1.))).sqrt();
        Difference {
            gap: self.gap,
            margin,
            changes: self.changes,
        }
    }
}

#[derive(Debug)]
pub struct Batch<T> {
    columns: Vec<Vec<Sample<T>>>,
}

impl<T> Batch<T> {
    /// In candidate order, then trial order, irrespective of worker count.
    pub fn samples(&self, candidate: usize) -> &[Sample<T>] {
        &self.columns[candidate]
    }

    pub fn mean(&self, candidate: usize) -> f64 {
        let v = self.samples(candidate);
        v.iter().map(|s| s.score).sum::<f64>() / v.len() as f64
    }

    pub fn difference(&self, a: usize, b: usize) -> Difference {
        let (left, right) = (self.samples(a), self.samples(b));
        let mut moments = Moments::default();
        for (x, y) in left.iter().zip(right) {
            moments.add(x.score - y.score);
        }
        moments.result()
    }
}

/// A trial index, not thread scheduling or candidate order, selects the seed.
/// The callback can score a single turn, a full match, or an entire run.
pub fn compare<W: Clone, P: Sync, T: Send>(
    plans: &[P],
    seed: u64,
    trials: usize,
    deal: impl Fn(u64) -> Result<W> + Sync,
    play: impl Fn(W, &P) -> Result<Sample<T>> + Sync,
) -> Result<Batch<T>> {
    let mut columns: Vec<_> = plans.iter().map(|_| Vec::with_capacity(trials)).collect();
    visit(plans, seed, trials, deal, play, |row| {
        for (col, value) in columns.iter_mut().zip(row) {
            col.push(value);
        }
    })?;
    Ok(Batch { columns })
}

/// Stream results in seed order with bounded scratch space. WebAssembly
/// workers fold one trial at a time. Native batches allow parallel play.
pub fn visit<W: Clone, P: Sync, T: Send>(
    plans: &[P],
    seed: u64,
    trials: usize,
    deal: impl Fn(u64) -> Result<W> + Sync,
    play: impl Fn(W, &P) -> Result<Sample<T>> + Sync,
    mut accept: impl FnMut(Vec<Sample<T>>),
) -> Result<()> {
    ensure!(
        !plans.is_empty() && trials > 0,
        "Provide at least one plan and one trial"
    );
    let run = |i: usize| -> Result<_> {
        let world = deal(seed.wrapping_add(i as u64))?;
        let mut row = Vec::with_capacity(plans.len());
        for plan in plans {
            let value = play(world.clone(), plan)?;
            ensure!(value.score.is_finite(), "Invalid score for trial {i}");
            row.push(value);
        }
        Ok(row)
    };
    #[cfg(target_arch = "wasm32")]
    for i in 0..trials {
        accept(run(i)?);
    }
    #[cfg(not(target_arch = "wasm32"))]
    for first in (0..trials).step_by(256) {
        let batch = (first..trials.min(first + 256))
            .into_par_iter()
            .map(run)
            .collect::<Vec<_>>();
        for row in batch {
            accept(row?);
        }
    }
    Ok(())
}

// A streaming comparison stores each pair's differences before it knows the
// leader. Each experiment owns the meaning and rendering of its other counts.
struct Candidate<R> {
    line: String,
    label: String,
    total: f64,
    detail: R,
}

pub(crate) struct Ranking<R> {
    rows: Vec<Candidate<R>>,
    differences: Vec<Vec<Moments>>,
}

impl<R: Default> Ranking<R> {
    pub fn new(names: impl Iterator<Item = (String, String)>) -> Self {
        let rows: Vec<_> = names
            .map(|(line, label)| Candidate {
                line,
                label,
                total: 0.,
                detail: R::default(),
            })
            .collect();
        let differences = (0..rows.len())
            .map(|i| vec![Moments::default(); i])
            .collect();
        Self { rows, differences }
    }

    pub fn add<T>(&mut self, samples: Vec<Sample<T>>, record: impl Fn(&mut R, T)) {
        debug_assert_eq!(samples.len(), self.rows.len());
        for (i, x) in samples.iter().enumerate() {
            for (j, y) in samples[..i].iter().enumerate() {
                self.differences[i][j].add(x.score - y.score);
            }
        }
        for (r, x) in self.rows.iter_mut().zip(samples) {
            r.total += x.score;
            record(&mut r.detail, x.detail);
        }
    }

    pub fn finish(
        self,
        seed: u64,
        trials: usize,
        horizon: usize,
        render: impl Fn(&R) -> Value,
    ) -> Value {
        let mut order: Vec<_> = (0..self.rows.len()).collect();
        order.sort_by(|&a, &b| {
            self.rows[b]
                .total
                .total_cmp(&self.rows[a].total)
                .then(self.rows[a].line.cmp(&self.rows[b].line))
        });
        let best = order[0];
        let mut rows = Vec::with_capacity(order.len());
        for i in order {
            let r = &self.rows[i];
            let mut row = render(&r.detail);
            row["line"] = json!(r.line);
            row["label"] = json!(r.label);
            row["score"] = json!(r.total / trials as f64);
            if i != best {
                let mut d = self.differences[i.max(best)][i.min(best)].result();
                // Use the totals that determined the ordering. An exact tie
                // must be +0 even when the paired mean rounded differently.
                d.gap = (r.total - self.rows[best].total) / trials as f64;
                let mut delta = json!(d);
                if trials < 2 {
                    delta["margin"] = Value::Null;
                }
                row["vs_best"] = delta;
            }
            rows.push(row);
        }
        json!({"seed":seed,"trials":trials,"horizon":horizon,"rows":rows})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streaming_ranking_breaks_ties_by_name_and_orients_gaps() {
        let mut ranking = Ranking::<()>::new(
            ["z", "a", "b"]
                .into_iter()
                .map(|name| (name.into(), name.into())),
        );
        for scores in [[1., 0., 1.], [0., 1., 1.]] {
            ranking.add(
                scores.map(|score| Sample { score, detail: () }).into(),
                |_, _| {},
            );
        }
        let report = ranking.finish(0, 2, 1, |_| json!({}));
        let rows = &report["rows"];
        assert_eq!(rows[0]["line"], "b");
        assert_eq!(rows[1]["line"], "a");
        assert_eq!(rows[2]["line"], "z");
        assert_eq!(rows[1]["vs_best"]["gap"], -0.5);
        assert_eq!(rows[1]["vs_best"], rows[2]["vs_best"]);
    }
    #[test]
    fn a_tied_score_exports_positive_zero_in_either_order() {
        let mut ranking = Ranking::<()>::new(
            ["z", "a"]
                .into_iter()
                .map(|name| (name.into(), name.into())),
        );
        for scores in [[1., 0.], [0., 1.]] {
            ranking.add(
                scores.map(|score| Sample { score, detail: () }).into(),
                |_, _| {},
            );
        }
        let report = ranking.finish(1, 2, 1, |_| json!({}));
        let tie = &report["rows"][1]["vs_best"];
        assert_eq!(tie["gap"].as_f64().unwrap().to_bits(), 0);
        assert_eq!(tie["changes"], 2);
    }

    #[test]
    fn one_deal_per_trial_and_paired_uncertainty() {
        let batch = compare(
            &[false, true],
            2,
            4,
            |seed| Ok(vec![seed]),
            |mut hand, raise| {
                let v = hand.pop().unwrap();
                Ok(Sample {
                    score: if *raise { (v % 2) as f64 } else { 0. },
                    detail: v,
                })
            },
        )
        .unwrap();
        assert_eq!(batch.mean(1), 0.5);
        assert!(
            batch
                .samples(0)
                .iter()
                .zip(batch.samples(1))
                .all(|(a, b)| a.detail == b.detail)
        );
        let d = batch.difference(1, 0);
        assert_eq!(d.changes, 2);
        assert_eq!(d.gap, 0.5);
        assert!((d.margin - 1.96 / (12f64).sqrt()).abs() < 1e-10);
    }
}
