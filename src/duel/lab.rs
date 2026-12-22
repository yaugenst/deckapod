//! Command-line experiments: `arena` measures playing strength, `tune` refits
//! the position estimate. Both are deterministic for a given seed.
use super::{
    arena::{self, Bot},
    brain::{FEATURES, WEIGHTS},
    cards::Library,
    table::{Match, Setup},
    *,
};
use crate::search::Settings;
use anyhow::{Context, Result, bail, ensure};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::time::Instant;

/// "random", "instinct" or an iteration count, optionally "N/explore/horizon/focus".
fn bot(name: &str) -> Result<Bot> {
    Ok(match name {
        "random" => Bot::Random,
        "instinct" => Bot::Instinct,
        _ => {
            let mut parts = name.split('/');
            let n = parts
                .next()
                .unwrap()
                .parse()
                .with_context(|| format!("unknown player {name}"))?;
            ensure!(n > 0, "a search needs iterations");
            let mut settings = Settings::default();
            if let Some(x) = parts.next() {
                settings.explore = x.parse()?;
            }
            if let Some(x) = parts.next() {
                settings.horizon = x.parse()?;
            }
            if let Some(x) = parts.next() {
                settings.focus = x.parse()?;
            }
            Bot::Search(n, settings)
        }
    })
}

/// Each deal is played twice with the players swapped, so neither gains from
/// a better deck, hand or seat.
fn arena(names: [&str; 2], games: u64, seed: u64) -> Result<Value> {
    let bots = [bot(names[0])?, bot(names[1])?];
    let lib = Library::standard();
    let n = lib.decks.len();
    let start = Instant::now();
    let pairs = games.div_ceil(2);
    let rows: Vec<_> = (0..pairs)
        .into_par_iter()
        .map(|i| {
            let decks = [i as usize % n, (i as usize / n) % n];
            let first = (i / (n * n) as u64 % 2) as u8;
            let swapped = [bots[1], bots[0]];
            let a = arena::play(lib, decks, first, seed + i, bots);
            let b = arena::play(lib, decks, first, seed + i, swapped);
            (decks, first, a, b)
        })
        .collect();
    let points = |o: Outcome, seat: u8| match o {
        Outcome::Won(s) => f64::from(u8::from(s == seat)),
        _ => 0.5,
    };
    let mut scores = vec![];
    let mut table = vec![vec![(0., 0u32); n]; n];
    let (mut lead, mut turns, mut actions) = (0., 0u64, 0);
    for (decks, first, a, b) in &rows {
        scores.push((points(a.outcome, 0) + points(b.outcome, 1)) / 2.);
        for r in [a, b] {
            lead += points(r.outcome, *first);
            turns += u64::from(r.turns);
            actions += r.actions;
            for seat in [0, 1u8] {
                let (us, them) = (decks[usize::from(seat)], decks[usize::from(1 - seat)]);
                let cell = &mut table[us][them];
                cell.0 += points(r.outcome, seat);
                cell.1 += 1;
            }
        }
    }
    // How often players won when they expected a given chance.
    let mut bins = [(0., 0., 0u32); 5];
    for r in rows.iter().flat_map(|(_, _, a, b)| [a, b]) {
        for &(seat, value) in &r.forecasts {
            let bin = &mut bins[((value * 5.) as usize).min(4)];
            bin.0 += value;
            bin.1 += points(r.outcome, seat);
            bin.2 += 1;
        }
    }
    let forecasts: Vec<_> = bins
        .iter()
        .filter(|b| b.2 > 0)
        .map(|(said, won, n)| json!({"expected": said / f64::from(*n), "won": won / f64::from(*n), "turns": n}))
        .collect();
    let count = scores.len() as f64;
    let mean = scores.iter().sum::<f64>() / count;
    let var = scores.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (count - 1.).max(1.);
    let played = 2. * count;
    let decks: serde_json::Map<_, _> = lib
        .decks
        .iter()
        .zip(&table)
        .map(|(d, row)| {
            let cells = row
                .iter()
                .map(|(won, n)| json!((won / f64::from(*n) * 100.).round() / 100.));
            let mirrorless = row
                .iter()
                .enumerate()
                .filter(|(i, _)| lib.decks[*i].key != d.key);
            let (won, n) = mirrorless.fold((0., 0), |(w, n), (_, c)| (w + c.0, n + c.1));
            (
                d.key.clone(),
                json!({"overall": won / f64::from(n.max(1)), "against": cells.collect::<Vec<_>>()}),
            )
        })
        .collect();
    Ok(json!({
        "players": names, "games": played, "score": mean,
        "margin": 1.96 * (var / count).sqrt(),
        "first_player": lead / played,
        "turns": turns as f64 / played,
        "decisions": actions as f64 / played,
        "seconds": start.elapsed().as_secs_f64(), "decks": decks,
        "forecasts": forecasts,
    }))
}

/// Logistic regression of the final result on the position at each turn start.
fn tune(name: &str, games: u64, seed: u64) -> Result<Value> {
    let bots = [bot(name)?; 2];
    let lib = Library::standard();
    let n = lib.decks.len();
    let rows: Vec<([f32; FEATURES], f64, bool)> = (0..games)
        .into_par_iter()
        .flat_map_iter(|i| {
            let decks = [i as usize % n, (i as usize / n) % n];
            let r = arena::play(lib, decks, (i / 16 % 2) as u8, seed + i, bots);
            let y = match r.outcome {
                Outcome::Won(0) => 1.,
                Outcome::Won(_) => 0.,
                _ => 0.5,
            };
            // Hold out whole games. Positions from one game are correlated.
            r.samples.into_iter().map(move |x| (x, y, i % 5 == 0))
        })
        .collect();
    let loss = |w: &[f64; FEATURES], held: bool| {
        let (mut sum, mut n) = (0., 0.);
        for (x, y, _) in rows.iter().filter(|r| r.2 == held) {
            let z: f64 = x.iter().zip(w).map(|(x, w)| f64::from(*x) * w).sum();
            sum += (1. + (-z).exp()).ln() + (1. - y) * z;
            n += 1.;
        }
        sum / n
    };
    let prior = WEIGHTS.map(f64::from);
    let mut w = prior;
    let scale: [f64; FEATURES] = std::array::from_fn(|i| {
        let sum: f64 = rows.iter().map(|r| f64::from(r.0[i]).powi(2)).sum();
        (sum / rows.len() as f64).sqrt().max(1e-3)
    });
    for _ in 0..1500 {
        let grad = rows
            .par_chunks(4096)
            .map(|chunk| {
                let mut g = [0.; FEATURES];
                for (x, y, _) in chunk.iter().filter(|r| !r.2) {
                    let z: f64 = x.iter().zip(&w).map(|(x, w)| f64::from(*x) * w).sum();
                    let e = 1. / (1. + (-z).exp()) - y;
                    for (g, x) in g.iter_mut().zip(x) {
                        *g += e * f64::from(*x);
                    }
                }
                g
            })
            .reduce(
                || [0.; FEATURES],
                |a, b| std::array::from_fn(|i| a[i] + b[i]),
            );
        for i in 0..FEATURES {
            let g = grad[i] / (0.8 * rows.len() as f64) + 1e-4 * w[i];
            w[i] -= 0.5 * g / scale[i].powi(2);
        }
    }
    Ok(json!({
        "positions": rows.len(), "weights": w.map(|x| (x * 1e4).round() / 1e4),
        "held_out_loss": {"before": loss(&prior, true), "after": loss(&w, true)},
    }))
}

pub fn run(args: &[String]) -> Result<Value> {
    let number = |i: usize, default: u64| -> Result<u64> {
        args.get(i).map_or(Ok(default), |s| Ok(s.parse()?))
    };
    match args.first().map(String::as_str) {
        Some("arena") => {
            let name = |i: usize| args.get(i).map(String::as_str).context("name two players");
            arena([name(1)?, name(2)?], number(3, 200)?.max(2), number(4, 1)?)
        }
        Some("tune") => {
            let player = args.get(1).map_or("300", String::as_str);
            tune(player, number(2, 2000)?.max(10), number(3, 1_000_000)?)
        }
        Some("match") => {
            let decks = [number(1, 0)? as usize, number(2, 1)? as usize];
            let mut game = Match::new(Setup {
                decks,
                seed: number(3, 1967)?,
                moves: vec![],
            })?;
            let moves = game.finish(number(4, 200)?.max(1) as usize)?;
            let last = game.decisions().pop().context("You never had a choice")?;
            let mut ranking = game.rank(Some(last))?;
            ranking.run(200);
            Ok(json!({"moves": moves, "view": game.view(), "ranking": ranking.view()}))
        }
        _ => bail!(
            "duel match [DECK] [DECK] [SEED] [ITERATIONS] | duel arena PLAYER PLAYER [GAMES] [SEED] | duel tune [PLAYER] [GAMES] [SEED]"
        ),
    }
}
