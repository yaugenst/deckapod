//! Paired matches from the opening offer. A trial chooses the same opponent,
//! seat and random streams for every policy under comparison.
use crate::{
    Study,
    catalog::Class,
    engine::World,
    opening::{self, Keep},
    paired, plans,
    policy::Style,
    report::{self, Summary},
    request::{balanced, default_seed},
    state::*,
};
use anyhow::{Result, ensure};
use rand::{RngCore, SeedableRng, rngs::StdRng, seq::IndexedRandom};
use serde::Deserialize;
use serde_json::{Value, json};

fn curve() -> Keep {
    Keep::Curve
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Strategy {
    style: Style,
    #[serde(default = "curve")]
    keep: Keep,
}
fn strategies() -> Vec<Strategy> {
    [Style::Balanced, Style::Pressure, Style::Control]
        .map(|style| Strategy {
            style,
            keep: Keep::Curve,
        })
        .to_vec()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    selfplay: bool,
    vs: Option<Class>,
    family: Option<String>,
    first: Option<bool>,
    #[serde(default = "default_seed")]
    seed: u64,
    trials: Option<usize>,
    horizon: Option<usize>,
    #[serde(default)]
    trace: bool,
    #[serde(default = "balanced")]
    opponent: Style,
    #[serde(default = "strategies")]
    strategies: Vec<Strategy>,
}

pub(crate) fn run(study: &Study, q: Request) -> Result<Value> {
    ensure!(q.selfplay, "Use selfplay=true or omit this field");
    let trials = q.trials.unwrap_or(256);
    let horizon = q.horizon.unwrap_or(30);
    ensure!(
        (1..=100_000).contains(&trials) && (1..=100).contains(&horizon),
        "Trials must be 1..100000 and horizon 1..100"
    );
    ensure!(
        (1..=16).contains(&q.strategies.len()),
        "Provide 1 to 16 strategies"
    );
    for (i, p) in q.strategies.iter().enumerate() {
        ensure!(!q.strategies[..i].contains(p), "Duplicate strategy");
    }
    let lists: Vec<_> = study
        .field
        .variants
        .iter()
        .filter(|v| {
            q.vs.is_none_or(|hero| v.hero == hero)
                && q.family.as_ref().is_none_or(|name| name == &v.name)
        })
        .collect();
    ensure!(!lists.is_empty(), "No matching opponents");
    let mut results = Summary::new(q.strategies.iter().map(|plan| {
        let name = format!("{:?} · {:?} keep", plan.style, plan.keep);
        (
            format!("{:?}/{:?}", plan.style, plan.keep).to_ascii_lowercase(),
            name,
        )
    }));
    paired::visit(
        &q.strategies,
        q.seed,
        trials,
        |seed| {
            let mut rng = StdRng::seed_from_u64(seed);
            let variant = *lists.choose(&mut rng).unwrap();
            let first = if q
                .first
                .unwrap_or(seed.wrapping_sub(q.seed).is_multiple_of(2))
            {
                Side::Us
            } else {
                Side::Them
            };
            Ok((variant, first, rng.next_u64(), q.trace && seed == q.seed))
        },
        |(v, first, seed, trace), strategy| {
            let mut w = World::new(&study.cat, &study.pools, [study.hero, v.hero], seed);
            opening::setup(
                &mut w,
                &study.cat.chef,
                &v.cards,
                first,
                seed,
                strategy.keep,
            )?;
            if trace {
                w.trace = Some(vec![]);
            }
            for _ in 0..2 * horizon {
                if w.outcome != Outcome::Open {
                    break;
                }
                w.begin();
                let style = if w.side == Side::Us {
                    strategy.style
                } else {
                    q.opponent
                };
                plans::finish(&mut w, style, false)?;
            }
            let after = trace.then(|| report::snapshot(&w));
            Ok(report::sample(w, None, after))
        },
        |row| results.add(row),
    )?;
    let mut out = results.finish(&study.cat, q.seed, trials, horizon);
    out["mode"] = json!("selfplay");
    out["opponents"] = json!(lists.len());
    out["warnings"] =
        json!(["Uniform sampling across matching lists. Starting effects can override the seat."]);
    Ok(out)
}
