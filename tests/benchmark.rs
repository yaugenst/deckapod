//! Native regression tests using the caller's private benchmark directory.
//! DECKAPOD_DATA=/path/to/data cargo test --release --test benchmark -- --ignored
#![cfg(not(target_arch = "wasm32"))]

use anyhow::{Context, Result};
use deckapod::{Study, data_root};
use rayon::ThreadPoolBuilder;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs};

#[derive(Deserialize)]
struct Game {
    n: u64,
    decisions: Vec<Decision>,
}

#[derive(Deserialize)]
struct Decision {
    frame: u64,
    q: Value,
    matches: u64,
    families: BTreeMap<String, f64>,
    forecast: Option<Forecast>,
}

#[derive(Deserialize)]
struct Forecast {
    trials: u64,
    horizon: u64,
}

fn games() -> Result<Vec<Game>> {
    let rows = fs::read_to_string(data_root().join("play/games.jsonl"))?;
    let games = rows
        .lines()
        .skip(33)
        .take(6)
        .map(serde_json::from_str)
        .collect::<Result<Vec<Game>, _>>()?;
    assert!(games.iter().map(|g| g.n).eq(34..=39));
    Ok(games)
}

#[test]
#[ignore = "requires local benchmark data"]
fn original_decisions_and_paired_counts() -> Result<()> {
    let study = Study::benchmark(&data_root())?;
    let (mut reads, mut positions, mut lines, mut trials, mut continuations) = (0, 0, 0, 0, 0);
    for game in games()? {
        for d in game.decisions {
            let label = format!("Game {}, frame {}", game.n, d.frame);
            let actual = study.run(d.q.clone()).with_context(|| label.clone())?;
            reads += 1;
            assert_eq!(actual["matches"], d.matches, "{label}");
            let families: BTreeMap<String, f64> =
                serde_json::from_value(actual["families"].clone())?;
            assert_eq!(families.len(), d.families.len(), "{label}");
            for (name, p) in d.families {
                assert!((families[&name] - p).abs() < 1e-12, "{label}: {name}");
            }
            let Some(expected) = d.forecast else {
                assert_eq!(actual["mode"], "read", "{label}");
                continue;
            };
            assert_eq!(actual["mode"], "position", "{label}");
            assert_eq!(actual["trials"], expected.trials, "{label}");
            assert_eq!(actual["horizon"], expected.horizon, "{label}");
            let mut requested: Vec<String> = serde_json::from_value(d.q["lines"].clone())?;
            let rows = actual["rows"]
                .as_array()
                .context("missing comparison rows")?;
            for row in rows {
                let i = requested
                    .iter()
                    .position(|k| row["line"] == *k)
                    .context("unexpected or repeated line")?;
                requested.swap_remove(i);
                let count = |k: &str| row[k].as_u64().unwrap();
                let total = count("wins") + count("losses") + count("draws") + count("open");
                assert_eq!(total, expected.trials, "{label}");
                let score = (count("wins") as f64 + (count("draws") + count("open")) as f64 / 2.)
                    / total as f64;
                assert_eq!(row["score"], score, "{label}");
                continuations += total;
            }
            assert!(requested.is_empty(), "{label}");
            positions += 1;
            lines += rows.len();
            trials += expected.trials;
        }
    }
    assert_eq!(
        (reads, positions, lines, trials, continuations),
        (38, 15, 50, 1812, 6140)
    );
    Ok(())
}

#[test]
#[ignore = "requires local benchmark data"]
fn independent_of_line_order_and_worker_count() -> Result<()> {
    let study = Study::benchmark(&data_root())?;
    let one = ThreadPoolBuilder::new().num_threads(1).build()?;
    let three = ThreadPoolBuilder::new().num_threads(3).build()?;
    for g in games()? {
        for d in g.decisions.into_iter().filter(|d| d.forecast.is_some()) {
            let mut q = d.q;
            q["trace"] = json!(true);
            let reference = one.install(|| study.run(q.clone()))?;
            let parallel = three.install(|| study.run(q.clone()))?;
            assert!(
                reference == parallel,
                "Worker dependence at {}/{}",
                g.n,
                d.frame
            );
            q["lines"].as_array_mut().unwrap().reverse();
            let reversed = three.install(|| study.run(q))?;
            assert!(
                parallel == reversed,
                "Line order dependence at {}/{}",
                g.n,
                d.frame
            );
        }
    }
    Ok(())
}

fn final_game_query(frame: u64) -> Result<Value> {
    let last = games()?.pop().unwrap();
    let mut q = last
        .decisions
        .into_iter()
        .find(|d| d.frame == frame)
        .context("missing decision")?
        .q;
    q["trials"] = json!(1);
    q["trace"] = json!(true);
    Ok(q)
}

#[test]
#[ignore = "requires local benchmark data"]
fn staff_can_break_on_replacement_or_last_swing() -> Result<()> {
    let study = Study::benchmark(&data_root())?;
    let mut q = final_game_query(52)?;
    q["lines"] = json!(["end"]);
    q["horizon"] = json!(1);
    q["giants"] = json!(9); // One shuffled card already accounted for in hand.
    let natural = q["n"].as_u64().unwrap();
    let base = study.run(q.clone())?;
    assert_eq!(base["rows"][0]["after"][1]["hand"], natural);
    // The additional generated weapon is a scenario, not a known hand card.
    let mut generated = q.clone();
    generated["generatedWeapons"] = json!(1);
    let report = study.run(generated)?;
    let row = &report["rows"][0];
    assert_eq!(row["after"][1]["hand"], natural + 1);
    assert_eq!(row["first"]["cleared"], 1);
    assert!(
        row["trace"]
            .as_array()
            .unwrap()
            .windows(2)
            .any(|events| events[0]["event"] == "play"
                && events[1] == json!({"event":"break","side":"them"}))
    );

    let (weapon, _) = q["weapon"].as_str().unwrap().rsplit_once('/').unwrap();
    q["weapon"] = json!(format!("{weapon}/1"));
    let report = study.run(q)?;
    let row = &report["rows"][0];
    let trace = row["trace"].as_array().unwrap();
    let hit = trace
        .iter()
        .position(|e| {
            e["event"] == "strike"
                && e["attacker"]["hero"] == "them"
                && e["target"]["minion"].is_number()
        })
        .unwrap();
    let broken = trace.iter().position(|e| e["event"] == "break").unwrap();
    assert!(hit < broken);
    assert_eq!(row["first"]["cleared"], 1);
    Ok(())
}

#[test]
#[ignore = "requires local benchmark data"]
fn forced_follow_up_precedes_the_single_revival() -> Result<()> {
    let study = Study::benchmark(&data_root())?;
    // This frame recorded a class read. Complete it with a controlled attack
    // to check timing while retaining the observed evidence and corpse count.
    let mut q = final_game_query(78)?;
    let corpses = q["corpses"].clone();
    q.as_object_mut().unwrap().extend(
        json!({
            "turn":10,"mana":0,"self":30,"life":1,"hero":1,"mine":["+CS3_020@8/8x"],
            "lines":["h>0 end"],"husk":true,"horizon":0
        })
        .as_object()
        .unwrap()
        .clone(),
    );
    let report = study.run(q)?;
    let row = &report["rows"][0];
    let trace = row["trace"].as_array().unwrap();
    let forced = trace.iter().position(|e| e["forced"] == true).unwrap();
    let revivals: Vec<_> = trace
        .iter()
        .enumerate()
        .filter(|(_, e)| e["event"] == "revive")
        .collect();
    assert_eq!(revivals.len(), 1);
    assert!(forced < revivals[0].0);
    assert_eq!(revivals[0].1["spent"], corpses);
    let foe = &row["after"][1];
    assert_eq!(foe["hp"], corpses);
    assert_eq!(foe["corpses"], 0);
    assert_eq!(foe["husk"], false);
    assert_eq!(row["open"], 1);
    Ok(())
}
