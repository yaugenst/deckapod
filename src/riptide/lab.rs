//! Command-line experiments: `arena` measures playing strength and how decks
//! fare, `tune` refits the position estimate, `watch` prints one match and
//! `match` plays one the way the page does.
use super::{
    arena::{self, Bot},
    brain::WEIGHTS,
    table::{Match, Setup},
    *,
};
use crate::{
    lab::{self, Bout},
    search::Settings,
};
use anyhow::{Context, Result, bail, ensure};
use rand::{SeedableRng, rngs::StdRng};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::time::Instant;

/// "random", "instinct" or an iteration count, optionally
/// "N/explore/horizon/focus" and "@FILE" with weights as `tune` prints them.
fn bot(name: &str) -> Result<Bot> {
    let (name, judge) = match name.split_once('@') {
        Some((name, path)) => {
            let tuned: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
            let mut lib = Library::standard().clone();
            lib.weights = serde_json::from_value(tuned["weights"].clone())?;
            (name, &*Box::leak(Box::new(lib)))
        }
        None => (name, Library::standard()),
    };
    Ok(match name {
        "random" => Bot::Random,
        "instinct" => Bot::Instinct,
        _ => {
            let mut parts = name.split('/');
            let n = parts.next().unwrap_or_default().parse();
            let n = n.with_context(|| format!("unknown player {name}"))?;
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
            Bot::Search(n, settings, judge)
        }
    })
}

/// Every pair of decks in turn, with either side going first.
fn pairing(i: u64, n: usize) -> ([usize; 2], u8) {
    let decks = [i as usize % n, (i as usize / n) % n];
    (decks, (i / (n * n) as u64 % 2) as u8)
}

fn arena(names: [&str; 2], games: u64, seed: u64) -> Result<Value> {
    let lib = Library::standard();
    let bots = [bot(names[0])?, bot(names[1])?];
    let start = Instant::now();
    let pairs: Vec<_> = (0..games.div_ceil(2))
        .into_par_iter()
        .map(|i| {
            let (decks, first) = pairing(i, lib.decks.len());
            [bots, [bots[1], bots[0]]].map(|bots| {
                let r = arena::play(lib, decks, first, seed + i, bots);
                Bout {
                    decks,
                    first,
                    winner: match r.outcome {
                        Outcome::Won(seat) => Some(seat),
                        _ => None,
                    },
                    turns: r.turns,
                    decisions: r.decisions,
                }
            })
        })
        .collect();
    let keys: Vec<_> = lib.decks.iter().map(|d| d.id.as_str()).collect();
    let mut report = lab::report(&keys, &pairs);
    report["players"] = json!(names);
    report["seconds"] = json!(start.elapsed().as_secs_f64());
    Ok(report)
}

fn tune(name: &str, games: u64, seed: u64) -> Result<Value> {
    let lib = Library::standard();
    let bots = [bot(name)?; 2];
    let rows: Vec<_> = (0..games)
        .into_par_iter()
        .flat_map_iter(|i| {
            let (decks, first) = pairing(i, lib.decks.len());
            let r = arena::play(lib, decks, first, seed + i, bots);
            let y = match r.outcome {
                Outcome::Won(seat) => f64::from(1 - seat),
                _ => 0.5,
            };
            r.samples.into_iter().map(move |x| (x, y, i % 5 == 0))
        })
        .collect();
    let (w, before, after) = lab::fit(&rows, WEIGHTS.map(f64::from));
    Ok(json!({
        "positions": rows.len(), "weights": w.map(|x| (x * 1e4).round() / 1e4),
        "held_out_loss": {"before": before, "after": after},
    }))
}

/// One match, move by move.
fn watch(name: &str, decks: [usize; 2], seed: u64) -> Result<Value> {
    let lib = Library::standard();
    let bot = bot(name)?;
    let mut g = Riptide::new(lib, decks.map(|d| &*lib.decks[d].cards), 0, seed);
    let mut rng = StdRng::seed_from_u64(seed);
    let mut lines = vec![];
    let title = |id: CardId| lib.card(id).name.as_str();
    while let Some(seat) = g.actor() {
        let action = bot.choose(&g, &mut rng);
        let me = &g.players[usize::from(seat)];
        let on = |uid: u16| g.find(uid).map_or("?", |(_, p)| title(p.def));
        let who = |w: Option<Who>| match w {
            None => String::new(),
            Some(Who::Player(p)) => format!(" on player {p}"),
            Some(Who::Card(uid)) => format!(" on {}", on(uid)),
            Some(Who::Item(uid)) => {
                let item = g.stack.iter().find(|i| i.uid == uid);
                format!(" on the spell {}", item.map_or("?", |i| title(i.def)))
            }
            Some(Who::Buried(def)) => format!(" on buried {}", title(def)),
        };
        let text = match action {
            Action::Land(i) => format!("land {}", title(me.hand[usize::from(i)].def)),
            Action::Cast(i, [a, b]) => {
                let name = title(me.hand[usize::from(i)].def);
                format!("cast {name}{}{}", who(a), who(b))
            }
            Action::Use(uid, [a, _]) => format!("use {}{}", on(uid), who(a)),
            Action::Attack(uid) => format!("attack with {}", on(uid)),
            Action::Block(a, b) => format!("block {} with {}", on(b), on(a)),
            other => format!("{other:?}"),
        };
        lines.push(format!(
            "turn {} {:?} player {seat} [{} vs {} life, {} cards, {} mana]: {text}",
            g.turn,
            g.step,
            g.players[0].life,
            g.players[1].life,
            me.hand.len(),
            me.mana()
        ));
        g.apply(action, &mut ());
    }
    Ok(json!({"outcome": g.outcome, "moves": lines}))
}

pub fn run(args: &[String]) -> Result<Value> {
    let number = |i: usize, default: u64| -> Result<u64> {
        args.get(i).map_or(Ok(default), |s| Ok(s.parse()?))
    };
    let name = |i: usize| args.get(i).map(String::as_str);
    match name(0) {
        Some("arena") => {
            let names = [1, 2].map(name);
            let [Some(a), Some(b)] = names else {
                bail!("name two players")
            };
            arena([a, b], number(3, 200)?.max(2), number(4, 1)?)
        }
        Some("tune") => tune(
            name(1).unwrap_or("instinct"),
            number(2, 2000)?.max(10),
            number(3, 1_000_000)?,
        ),
        Some("watch") => {
            let decks = [number(2, 0)? as usize, number(3, 1)? as usize];
            let n = Library::standard().decks.len();
            ensure!(decks.iter().all(|&d| d < n), "there are {n} decks");
            watch(name(1).unwrap_or("instinct"), decks, number(4, 1967)?)
        }
        Some("match") => {
            let mut game = Match::new(Setup {
                decks: [number(1, 0)? as usize, number(2, 1)? as usize],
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
            "riptide match [DECK] [DECK] [SEED] [ITERATIONS] | riptide arena PLAYER PLAYER [GAMES] [SEED] | riptide tune [PLAYER] [GAMES] [SEED] | riptide watch [PLAYER] [DECK] [DECK] [SEED]"
        ),
    }
}
