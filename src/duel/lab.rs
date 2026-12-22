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
use crate::{
    lab::{self, Bout},
    search::Settings,
};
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
    let bout = |decks, first, r: &arena::Record| Bout {
        decks,
        first,
        winner: match r.outcome {
            Outcome::Won(seat) => Some(seat),
            _ => None,
        },
        turns: r.turns,
        decisions: r.actions,
    };
    let bouts: Vec<_> = (rows.iter())
        .map(|(decks, first, a, b)| [bout(*decks, *first, a), bout(*decks, *first, b)])
        .collect();
    let keys: Vec<_> = lib.decks.iter().map(|d| d.key.as_str()).collect();
    let mut report = lab::report(&keys, &bouts);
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
    let records = rows.iter().flat_map(|(_, _, a, b)| [a, b]);
    for (r, bout) in records.zip(bouts.iter().flatten()) {
        for &(seat, value) in &r.forecasts {
            let bin = &mut bins[((value * 5.) as usize).min(4)];
            bin.0 += value;
            bin.1 += bout.points(seat);
            bin.2 += 1;
        }
    }
    let forecasts: Vec<_> = bins
        .iter()
        .filter(|b| b.2 > 0)
        .map(|(said, won, n)| json!({"expected": said / f64::from(*n), "won": won / f64::from(*n), "turns": n}))
        .collect();
    report["players"] = json!(names);
    report["seconds"] = json!(start.elapsed().as_secs_f64());
    report["forecasts"] = json!(forecasts);
    report["habits"] = json!(habits);
    Ok(report)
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
    let (w, before, after) = lab::fit(&rows, lib.weights.map(f64::from));
    Ok(json!({
        "positions": rows.len(), "weights": w.map(|x| (x * 1e4).round() / 1e4),
        "held_out_loss": {"before": before, "after": after},
    }))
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
