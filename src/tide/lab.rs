//! Command-line experiments: `runs` measures how far a player gets, `tune`
//! refits how the computer judges a run and `watch` follows the crab through
//! one. All are deterministic for a seed.
use super::{brain::*, cards::Library, table, weigh::Weighing, *};
use crate::search::{Game, Search, Settings, instinctive};
use anyhow::{Context, Result, bail};
use rand::{SeedableRng, rngs::StdRng};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::time::Instant;

/// How a run went.
struct Record {
    tides: u8,
    won: bool,
    /// Where it stood after each tide, to learn from.
    states: Vec<(u8, [f32; FEATURES])>,
    shelf: Vec<u8>,
    /// How each played hand scored against its tide.
    kinds: [u32; KINDS],
    pearls: i16,
    guest: Option<u8>,
    decisions: u32,
}

#[derive(Clone, Copy)]
enum Player {
    Instinct(f32),
    Search(usize, Settings),
    Weigh(usize),
}

/// "instinct" with an optional "/FOCUS", "weigh/PLAYOUTS", or "N/EXPLORE/HORIZON/FOCUS".
fn player(name: &str) -> Result<Player> {
    let mut parts = name.split('/');
    let first = parts.next().unwrap_or_default();
    if first == "instinct" {
        return Ok(Player::Instinct(parts.next().map_or(Ok(1.), str::parse)?));
    }
    if first == "weigh" {
        let n = parts.next().context("weigh needs a number of playouts")?;
        return Ok(Player::Weigh(n.parse()?));
    }
    let n = first
        .parse()
        .with_context(|| format!("Unknown player {name}"))?;
    let mut s = settings();
    if let Some(x) = parts.next() {
        s.explore = x.parse()?;
    }
    if let Some(x) = parts.next() {
        s.horizon = x.parse()?;
    }
    if let Some(x) = parts.next() {
        s.focus = x.parse()?;
    }
    Ok(Player::Search(n, s))
}

fn play(player: Player, run: Run) -> Record {
    let seed = run.seed;
    let mut mind = Mind::new(run);
    let mut rng = StdRng::seed_from_u64(!seed);
    let (mut actions, mut odds) = (vec![], vec![]);
    let mut record = Record {
        tides: 0,
        won: false,
        states: vec![],
        shelf: vec![],
        kinds: [0; KINDS],
        pearls: 0,
        guest: None,
        decisions: 0,
    };
    let mut tide = 0;
    while mind.actor().is_some() {
        if mind.run.tide > tide {
            tide = mind.run.tide;
            record.states.push((tide, mind.run.features()));
        }
        actions.clear();
        mind.actions(&mut actions);
        let action = match player {
            _ if actions.len() == 1 => actions[0],
            Player::Instinct(focus) => {
                actions[instinctive(&mind, &actions, focus, &mut odds, &mut rng)]
            }
            Player::Weigh(n) => {
                let salt = seed ^ u64::from(record.decisions) << 32;
                Weighing::new(mind.run, None, salt).decide(n)
            }
            Player::Search(n, settings) => {
                let salt = seed ^ u64::from(record.decisions) << 32;
                let mut search = Search::new(mind.clone(), 0, salt, settings);
                search.run(n);
                search.best().expect("a decision has moves")
            }
        };
        record.decisions += 1;
        if let Action::Play(cards) = action {
            record.kinds[mind.run.scene().tally(cards, &mut ()).kind as usize] += 1;
        }
        record.guest = mind.run.visitor().map(|_| mind.run.guest);
        mind.apply(action);
    }
    let run = mind.run;
    record.tides = run.tide;
    record.won = run.phase == Phase::Won;
    record.shelf = run.shelf.iter().map(|m| m.shell).collect();
    record.pearls = run.pearls;
    record
}

fn runs(lib: &'static Library, name: &str, n: u64, seed: u64) -> Result<Value> {
    let player = player(name)?;
    let start = Instant::now();
    let records: Vec<_> = (0..n)
        .into_par_iter()
        .map(|i| play(player, Run::new(lib, seed + i)))
        .collect();
    let count = n as f64;
    let mean = records.iter().map(|r| f64::from(r.tides)).sum::<f64>() / count;
    let var = (records.iter())
        .map(|r| (f64::from(r.tides) - mean).powi(2))
        .sum::<f64>()
        / count;
    let won = records.iter().filter(|r| r.won).count() as f64 / count;
    let mut lost = vec![0; usize::from(lib.tides())];
    let mut guests = vec![0; lib.guests.len()];
    for r in records.iter().filter(|r| !r.won) {
        lost[usize::from(r.tides)] += 1;
        if let Some(g) = r.guest {
            guests[usize::from(g)] += 1;
        }
    }
    let mut kinds = [0; KINDS];
    let mut shells: Vec<(usize, f64, u32)> = (0..lib.shells.len()).map(|i| (i, 0., 0)).collect();
    for r in &records {
        for (sum, n) in kinds.iter_mut().zip(r.kinds) {
            *sum += n;
        }
        for &s in &r.shelf {
            let s = &mut shells[usize::from(s)];
            s.1 += f64::from(r.tides);
            s.2 += 1;
        }
    }
    shells.sort_by_key(|s| std::cmp::Reverse(s.2));
    let shells: Vec<_> = (shells.iter())
        .map(|&(i, sum, n)| format!("{} {n} {:.1}", lib.shells[i].id, sum / f64::from(n.max(1))))
        .collect();
    let guests: Vec<_> = (guests.iter().enumerate())
        .map(|(i, n)| format!("{} {n}", lib.guests[i].id))
        .collect();
    let decisions = records.iter().map(|r| f64::from(r.decisions)).sum::<f64>() / count;
    Ok(json!({
        "player": name, "runs": n, "tides": mean, "margin": 1.96 * (var / count).sqrt(), "won": won,
        "lost_in_tide": lost, "lost_to": guests, "kinds": kinds, "shells": shells,
        "pearls_left": records.iter().map(|r| f64::from(r.pearls)).sum::<f64>() / count,
        "decisions": decisions, "seconds": start.elapsed().as_secs_f64(),
    }))
}

/// How much further a run gets with each shell as a present at the start.
fn gifts(lib: &'static Library, name: &str, n: u64, seed: u64) -> Result<Value> {
    let player = player(name)?;
    let mean = |gift: Option<u8>| {
        let runs = (0..n).into_par_iter().map(|i| {
            let mut run = Run::new(lib, seed + i);
            if let Some(shell) = gift {
                run.shelve(shell);
            }
            let r = play(player, run);
            (f64::from(r.tides), f64::from(u8::from(r.won)))
        });
        let (tides, won) = runs.reduce(|| (0., 0.), |a, b| (a.0 + b.0, a.1 + b.1));
        (tides / n as f64, won / n as f64)
    };
    let base = mean(None);
    let mut rows: Vec<_> = (0..lib.shells.len())
        .map(|i| (i, mean(Some(i as u8))))
        .collect();
    rows.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    let rows: Vec<_> = (rows.iter())
        .map(|&(i, (tides, won))| {
            let (tides, won) = (tides - base.0, 100. * (won - base.1));
            format!("{} {tides:+.2} tides {won:+.0}% won", lib.shells[i].id)
        })
        .collect();
    Ok(json!({"runs": n, "tides": base.0, "won": base.1, "gifts": rows}))
}

/// Fit the share of the remaining tides a run goes on to beat.
fn tune(lib: &'static Library, name: &str, n: u64, seed: u64) -> Result<Value> {
    let player = player(name)?;
    let all = f64::from(lib.tides());
    let rows: Vec<(bool, [f64; FEATURES], f64)> = (0..n)
        .into_par_iter()
        .flat_map_iter(|i| {
            let r = play(player, Run::new(lib, seed + i));
            let end = f64::from(r.tides);
            let states = r.states.into_iter().filter(|s| f64::from(s.0) < all);
            let row = move |(tide, x): (u8, [f32; FEATURES])| {
                let tide = f64::from(tide);
                (i % 5 == 0, x.map(f64::from), (end - tide) / (all - tide))
            };
            states.map(row).collect::<Vec<_>>()
        })
        .collect();
    let guess = |x: &[f64; FEATURES], w: &[f64; FEATURES]| {
        1. / (1. + (-x.iter().zip(w).map(|(x, w)| x * w).sum::<f64>()).exp())
    };
    let error = |w: &[f64; FEATURES]| {
        let held: Vec<_> = rows.iter().filter(|r| r.0).collect();
        held.iter()
            .map(|r| (guess(&r.1, w) - r.2).powi(2))
            .sum::<f64>()
            / held.len() as f64
    };
    let before = lib.weights.map(f64::from);
    let mut w = before;
    for _ in 0..12 {
        let mut hess = [[0.; FEATURES]; FEATURES];
        let mut grad = [0.; FEATURES];
        for (_, x, y) in rows.iter().filter(|r| !r.0) {
            let p = guess(x, &w);
            for i in 0..FEATURES {
                grad[i] += (p - y) * x[i];
                for j in 0..FEATURES {
                    hess[i][j] += p * (1. - p) * x[i] * x[j];
                }
            }
        }
        for i in 0..FEATURES {
            hess[i][i] += 1.;
            grad[i] += w[i];
        }
        for (w, step) in w.iter_mut().zip(crate::duel::lab::solve(hess, grad)) {
            *w -= step;
        }
    }
    Ok(json!({
        "states": rows.len(), "error": {"before": error(&before), "after": error(&w)},
        "weights": w.map(|x| (x * 1e3).round() / 1e3).to_vec(),
    }))
}

/// A run of the page's crab, and its last decision compared with the other moves.
fn watch(thought: usize, seed: u64) -> Result<Value> {
    let fresh = table::Setup {
        seed,
        moves: vec![],
    };
    let mut rival = table::Rival::new(fresh, thought)?;
    while rival.step() {}
    let run = rival.view();
    let moves: Vec<Action> = serde_json::from_value(run["moves"].clone())?;
    let last = moves.len() - 1;
    let voyage = table::Voyage::new(table::Setup { seed, moves })?;
    let mut ranking = voyage.weigh(Some(last))?;
    ranking.run(40);
    Ok(json!({"run": run, "ranking": ranking.view()}))
}

pub fn run(args: &[String]) -> Result<Value> {
    let mut args = args.to_vec();
    let mut lib = Library::standard().clone();
    // Try other content or weights without rebuilding.
    while let Some(i) = args.iter().position(|a| a == "--set" || a == "--weights") {
        let path = args.get(i + 1).context("Name a file")?;
        let text = std::fs::read_to_string(path)?;
        if args[i] == "--set" {
            let weights = lib.weights;
            lib = Library::parse(&text)?;
            lib.weights = weights;
        } else {
            let tuned: Value = serde_json::from_str(&text)?;
            lib.weights = serde_json::from_value(tuned["weights"].clone())?;
        }
        args.drain(i..i + 2);
    }
    let lib: &'static Library = Box::leak(Box::new(lib));
    let number = |i: usize, default: u64| args.get(i).map_or(Ok(default), |x| x.parse());
    let name = args.get(1).map_or("instinct", String::as_str);
    match args.first().map(String::as_str) {
        Some("runs") => runs(lib, name, number(2, 200)?.max(1), number(3, 1)?),
        Some("gifts") => gifts(lib, name, number(2, 1000)?.max(1), number(3, 1)?),
        Some("tune") => tune(lib, name, number(2, 1000)?.max(10), number(3, 5_000_000)?),
        Some("watch") => watch(number(1, 60)? as usize, number(2, 1)?),
        _ => bail!(
            "deckapod tide runs | gifts | tune, each with [PLAYER] [RUNS] [SEED]\n\
             deckapod tide watch [PLAYOUTS] [SEED]"
        ),
    }
}
