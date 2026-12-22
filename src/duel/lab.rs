//! Command-line experiments: `arena` measures playing strength, `tune` refits
//! the position estimate. Both are deterministic for a given seed.
use super::{
    arena::{self, Bot},
    brain::FEATURES,
    cards::Library,
    import::{Cover, import},
    style::{Style, Taste},
    table::{Choice, Match, Setup},
    text::describe,
    *,
};
use crate::search::Settings;
use anyhow::{Context, Result, bail, ensure};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::time::Instant;

/// The built-in set, or the cards of a file. A file of weights, as `tune` prints
/// them, replaces how positions are judged.
fn library(cards: Option<&str>, weights: Option<&str>) -> Result<&'static Library> {
    let mut lib = match cards {
        Some(path) => import(&std::fs::read_to_string(path)?)?.library,
        None => Library::low_tide(),
    };
    if let Some(path) = weights {
        let tuned: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        lib.weights = serde_json::from_value(tuned["weights"].clone())?;
    }
    Ok(Box::leak(Box::new(lib)))
}

/// "random", "instinct" or an iteration count, optionally
/// "N/explore/horizon/focus", "@FILE" with other weights and "~STYLE:HOW-MUCH".
fn bot(name: &str, cards: Option<&str>) -> Result<Bot> {
    let (name, taste) = match name.split_once('~') {
        Some((name, style)) => {
            let (style, much) = match style.split_once(':') {
                Some((style, much)) => (style, Some(much.parse()?)),
                None => (style, None),
            };
            let taste = Taste::from(serde_json::from_value::<Style>(json!(style))?);
            (name, Taste(taste.0, much.unwrap_or(taste.1)))
        }
        None => (name, Taste::default()),
    };
    let (name, weights) = match name.split_once('@') {
        Some((name, path)) => (name, Some(path)),
        None => (name, None),
    };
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
            Bot::Search(n, settings, library(cards, weights)?, taste)
        }
    })
}

/// Each deal is played twice with the players swapped, so neither gains from
/// a better deck, hand or seat.
fn arena(cards: Option<&str>, names: [&str; 2], games: u64, seed: u64) -> Result<Value> {
    let lib = library(cards, None)?;
    let bots = [bot(names[0], cards)?, bot(names[1], cards)?];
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
    let habits = [0, 1].map(|bot| {
        let (mut attacks, mut face, mut plays, mut cost) = (0, 0, 0, 0);
        for (_, _, a, b) in &rows {
            for h in [a.habits[bot], b.habits[1 - bot]] {
                attacks += h.attacks;
                face += h.face;
                plays += h.plays;
                cost += h.cost;
            }
        }
        let share = |x: u32, n: u32| f64::from(x) / f64::from(n.max(1));
        json!({"face": share(face, attacks), "cost": share(cost, plays)})
    });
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
        "forecasts": forecasts, "habits": habits,
    }))
}

/// Logistic regression of the final result on the position at each turn start.
fn tune(cards: Option<&str>, name: &str, games: u64, seed: u64) -> Result<Value> {
    let lib = library(cards, None)?;
    let bots = [bot(name, cards)?; 2];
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
    let prior = lib.weights.map(f64::from);
    let mut w = prior;
    // Newton's method. Many features move together, such as attack and health on
    // the board, and plain gradient descent diverges on them.
    let train: Vec<_> = rows.iter().filter(|r| !r.2).collect();
    for _ in 0..12 {
        let (mut hess, mut grad) = train
            .par_chunks(4096)
            .map(|chunk| {
                let (mut h, mut g) = ([[0.; FEATURES]; FEATURES], [0.; FEATURES]);
                for (x, y, _) in chunk {
                    let x = x.map(f64::from);
                    let z: f64 = x.iter().zip(&w).map(|(x, w)| x * w).sum();
                    let p = 1. / (1. + (-z).exp());
                    for i in 0..FEATURES {
                        g[i] += (p - y) * x[i];
                        for j in 0..FEATURES {
                            h[i][j] += p * (1. - p) * x[i] * x[j];
                        }
                    }
                }
                (h, g)
            })
            .reduce(
                || ([[0.; FEATURES]; FEATURES], [0.; FEATURES]),
                |mut a, b| {
                    for i in 0..FEATURES {
                        a.1[i] += b.1[i];
                        for j in 0..FEATURES {
                            a.0[i][j] += b.0[i][j];
                        }
                    }
                    a
                },
            );
        // A light pull towards the old weights settles what the games never show.
        for i in 0..FEATURES {
            hess[i][i] += 5.;
            grad[i] += 5. * (w[i] - prior[i]);
        }
        let step = solve(hess, grad);
        for (w, step) in w.iter_mut().zip(step) {
            *w -= step;
        }
    }
    Ok(json!({
        "positions": rows.len(), "weights": w.map(|x| (x * 1e4).round() / 1e4),
        "held_out_loss": {"before": loss(&prior, true), "after": loss(&w, true)},
    }))
}

/// Solve `a * x = b` for a positive definite matrix by elimination.
fn solve(mut a: [[f64; FEATURES]; FEATURES], mut b: [f64; FEATURES]) -> [f64; FEATURES] {
    for i in 0..FEATURES {
        let (row, right) = (a[i], b[i]);
        for j in (0..FEATURES).filter(|&j| j != i) {
            let factor = a[j][i] / row[i];
            for (x, y) in a[j].iter_mut().zip(&row) {
                *x -= factor * y;
            }
            b[j] -= factor * right;
        }
    }
    std::array::from_fn(|i| b[i] / a[i][i])
}

/// What the engine makes of a card file: its own words for each card next to
/// the printed ones, for reading side by side.
fn read(json: &str, prefix: &str) -> Result<Value> {
    let start = Instant::now();
    let file = import(json)?;
    let seconds = start.elapsed().as_secs_f64();
    let mut cards: Vec<_> = file
        .reports
        .iter()
        .filter(|(id, _)| id.starts_with(prefix))
        .collect();
    cards.sort_by_key(|(_, r)| r.id);
    let count = |cover| cards.iter().filter(|(_, r)| r.cover == cover).count();
    let rows: Vec<_> = cards
        .iter()
        .map(|(id, r)| {
            let card = &file.library[r.id];
            json!({"id": id, "name": card.name, "cover": r.cover, "unread": r.unread,
                "printed": card.text, "played": describe(&file.library, card)})
        })
        .collect();
    Ok(
        json!({"seconds": seconds, "full": count(Cover::Full), "part": count(Cover::Part),
        "none": count(Cover::None), "cards": rows}),
    )
}

pub fn run(args: &[String]) -> Result<Value> {
    // "--cards FILE" plays with real cards instead of the built-in set.
    let (args, cards) = match args {
        [flag, path, rest @ ..] if flag == "--cards" => (rest, Some(path.as_str())),
        _ => (args, None),
    };
    let number = |i: usize, default: u64| -> Result<u64> {
        args.get(i).map_or(Ok(default), |s| Ok(s.parse()?))
    };
    match args.first().map(String::as_str) {
        Some("arena") => {
            let name = |i: usize| args.get(i).map(String::as_str).context("name two players");
            arena(
                cards,
                [name(1)?, name(2)?],
                number(3, 200)?.max(2),
                number(4, 1)?,
            )
        }
        Some("tune") => {
            let player = args.get(1).map_or("300", String::as_str);
            tune(
                cards,
                player,
                number(2, 2000)?.max(10),
                number(3, 1_000_000)?,
            )
        }
        Some("match") => {
            let decks = [number(1, 0)? as usize, number(2, 1)? as usize];
            let mut game = Match::new(Setup {
                decks: decks.map(Choice::Listed),
                seed: number(3, 1967)?,
                moves: vec![],
                style: Style::Even,
            })?;
            let moves = game.finish(number(4, 200)?.max(1) as usize)?;
            let last = game.decisions().pop().context("You never had a choice")?;
            let mut ranking = game.rank(Some(last))?;
            ranking.run(200);
            Ok(json!({"moves": moves, "view": game.view(), "ranking": ranking.view()}))
        }
        Some("read") => {
            let path = args.get(1).context("name a card file")?;
            let set = args.get(2).map_or("", String::as_str);
            read(&std::fs::read_to_string(path)?, set)
        }
        _ => bail!(
            "duel match [DECK] [DECK] [SEED] [ITERATIONS] | duel arena PLAYER PLAYER [GAMES] [SEED] | duel tune [PLAYER] [GAMES] [SEED] | duel read FILE [ID PREFIX]"
        ),
    }
}
