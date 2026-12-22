//! Experiments: how far does a diver get, what stops it and what helps.
use super::{
    brain::instinct,
    table::{Descent, Setup},
    *,
};
use anyhow::{Context, Result, bail};
use rand::{SeedableRng, rngs::StdRng, seq::IndexedRandom};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Instant};

#[derive(Clone, Copy)]
pub enum Bot {
    Random,
    /// For the crab, this lets every creature do as it likes.
    Instinct,
    /// For the diver, playouts for a choice in a fight and for one between
    /// fights. For the crab, iterations for each creature.
    Search(usize, usize),
}
impl Bot {
    fn named(name: &str) -> Result<Self> {
        Ok(match name {
            "random" => Self::Random,
            "instinct" => Self::Instinct,
            _ => {
                let (n, m) = name.split_once('/').unwrap_or((name, "0"));
                let read = |x: &str| x.parse().with_context(|| format!("unknown player {name}"));
                Self::Search(read(n)?, read(m)?)
            }
        })
    }
    fn choose(self, run: &Dive, focus: f32, rng: &mut StdRng) -> Action {
        let mut actions = vec![];
        match self {
            Self::Search(n, _) if n > 0 && matches!(run.phase, Phase::Plan(_)) => {
                brain::plan(run, n, rng.random())
            }
            Self::Search(n, m) => {
                let playouts = if run.fighting() { n } else { m };
                if playouts > 0 {
                    weigh::choose(run, playouts, rng.random())
                } else {
                    instinct(run, &mut actions, &mut vec![], focus, rng)
                }
            }
            Self::Random => {
                run.options(&mut actions);
                *actions.choose(rng).expect("there is a move")
            }
            Self::Instinct => instinct(run, &mut actions, &mut vec![], focus, rng),
        }
    }
}

pub struct Trip {
    pub run: Dive,
    /// Each fight: who it was, health lost and turns.
    pub fights: Vec<(Rank, Vec<u8>, i16, u8, bool)>,
    /// Cards taken and cards left behind.
    pub picks: Vec<(u8, bool)>,
    pub decisions: usize,
}

/// One run. `focus` says how closely instinct is followed.
pub fn trip(lib: &'static Library, seed: u64, diver: Bot, crab: Bot, focus: f32) -> Trip {
    let mut run = Dive::new(lib, seed);
    let mut rng = StdRng::seed_from_u64(!seed);
    let (mut fights, mut picks, mut decisions) = (vec![], vec![], 0);
    let mut crowd = vec![];
    while !run.over() {
        let bot = if matches!(run.phase, Phase::Plan(_)) {
            crab
        } else {
            diver
        };
        let soft = if bot_is_crab(&run) { 1. } else { focus };
        let action = bot.choose(&run, soft, &mut rng);
        decisions += 1;
        if run.phase == Phase::Loot {
            for (i, item) in run.loot.iter().enumerate() {
                picks.push((item.def, action == Action::Take(i as u8)));
            }
        }
        let was = run.fighting();
        run.apply(action, &mut ());
        if run.fighting() && !was {
            crowd = run.fight.foes.iter().map(|f| f.def).collect();
        }
        // A fight can also begin and end within one move.
        if was && !run.fighting() {
            let lost = run.fight.before - run.you.health;
            let dead = run.phase == Phase::Lost;
            fights.push((run.fight.rank, crowd.clone(), lost, run.fight.turn, dead));
        }
    }
    Trip {
        run,
        fights,
        picks,
        decisions,
    }
}
fn bot_is_crab(run: &Dive) -> bool {
    matches!(run.phase, Phase::Plan(_))
}

fn runs(diver: Bot, crab: Bot, n: u64, seed: u64) -> Value {
    let lib = Library::standard();
    let start = Instant::now();
    let trips: Vec<_> = (seed..seed + n)
        .into_par_iter()
        .map(|s| trip(lib, s, diver, crab, 3.))
        .collect();
    let share = |x: usize| (x as f64 / n as f64 * 1000.).round() / 1000.;
    let won = trips.iter().filter(|t| t.run.phase == Phase::Won).count();
    let deep = |d: u8| {
        let there = trips
            .iter()
            .filter(|t| t.run.depth >= d || t.run.phase == Phase::Won);
        share(there.count())
    };
    let mut foes: BTreeMap<String, (u32, f64, f64, u32)> = BTreeMap::new();
    for (rank, crowd, lost, turns, dead) in trips.iter().flat_map(|t| &t.fights) {
        let names: Vec<_> = crowd.iter().map(|&f| lib.foe(f).id.as_str()).collect();
        let depth = lib
            .shoals
            .iter()
            .find(|s| s.defs == *crowd)
            .map_or(9, |s| s.depth);
        let key = format!("{depth} {} {}", *rank as u8, names.join("+"));
        let e = foes.entry(key).or_default();
        e.0 += 1;
        e.1 += f64::from(*lost);
        e.2 += f64::from(*turns);
        e.3 += u32::from(*dead);
    }
    let foes: BTreeMap<_, _> = (foes.into_iter())
        .map(|(k, (n, lost, turns, dead))| {
            let n = f64::from(n);
            let line = format!(
                "{n:.0} times, loses {:.1} in {:.1} turns, deadly {:.0}%",
                lost / n,
                turns / n,
                f64::from(dead) / n * 100.
            );
            (k, line)
        })
        .collect();
    let mean = |f: &dyn Fn(&Trip) -> f64| trips.iter().map(f).sum::<f64>() / n as f64;
    let p = share(won);
    json!({
        "runs": n, "won": p, "margin": (1.96 * (p * (1. - p) / n as f64).sqrt() * 1000.).round() / 1000.,
        "reached": [deep(1), deep(2)],
        "rooms": mean(&|t| f64::from(t.run.rooms)),
        "deck": mean(&|t| t.run.deck.len() as f64),
        "finds": mean(&|t| t.run.finds.len() as f64),
        "decisions": mean(&|t| t.decisions as f64),
        "foes": foes, "seconds": start.elapsed().as_secs_f64(),
    })
}

/// What a card is worth to a run that is offered it, against taking nothing, and
/// what sharpening each card brings, against leaving. In rooms.
fn gifts(n: u64, deals: usize, seed: u64) -> Value {
    let lib = Library::standard();
    let found: Vec<_> = (seed..seed + n)
        .into_par_iter()
        .flat_map_iter(|s| {
            let mut run = Dive::new(lib, s);
            let mut rng = StdRng::seed_from_u64(!s);
            let mut found = vec![];
            while !run.over() {
                let (loot, pocket) = (run.phase == Phase::Loot, run.phase == Phase::Pocket);
                if (loot || pocket) && rng.random_bool(0.4) {
                    let mut w = weigh::Weighing::new(run, rng.random());
                    w.run(deals);
                    let last = w.mean(w.moves.len() - 1);
                    for (i, m) in w.moves.iter().enumerate() {
                        let gain = w.mean(i) - last;
                        match m.action {
                            Action::Take(k) => {
                                let item = run.loot[usize::from(k)];
                                found.push((0, item.def, gain));
                            }
                            Action::Card(k) => found.push((1, run.deck[usize::from(k)].def, gain)),
                            Action::Rest => found.push((2, 0, gain)),
                            _ => {}
                        }
                    }
                }
                // Loose choices, so that all kinds of decks come up.
                let soft = if run.fighting() { 3. } else { 0.7 };
                let action = instinct(&run, &mut vec![], &mut vec![], soft, &mut rng);
                run.apply(action, &mut ());
            }
            found
        })
        .collect();
    let table = |kind: u8| {
        let mut sums = vec![(0., 0u32); lib.cards.len()];
        for &(k, def, gain) in &found {
            if k == kind {
                let s = &mut sums[usize::from(def)];
                (s.0, s.1) = (s.0 + gain, s.1 + 1);
            }
        }
        let mut rows: Vec<_> = (sums.iter().enumerate())
            .filter(|(_, s)| s.1 > 0)
            .map(|(i, s)| (s.0 / f64::from(s.1), lib.cards[i].id.as_str(), s.1))
            .collect();
        rows.sort_by(|a, b| b.0.total_cmp(&a.0));
        rows.into_iter()
            .map(|(x, id, n)| json!([id, (x * 1000.).round() / 1000., n]))
            .collect::<Vec<_>>()
    };
    json!({"cards": table(0), "sharpening": table(1), "resting": table(2)})
}

fn watch(diver: Bot, crab: Bot, seed: u64) -> Value {
    let lib = Library::standard();
    let mut run = Dive::new(lib, seed);
    let mut rng = StdRng::seed_from_u64(!seed);
    let mut lines = vec![];
    while !run.over() {
        let bot = if bot_is_crab(&run) { crab } else { diver };
        let action = bot.choose(&run, 3., &mut rng);
        let name = |i: Item| {
            let c = lib.card(i.def);
            format!("{}{}", c.name, if i.sharp { "+" } else { "" })
        };
        let held = |i: u8| {
            let h = run.fight.hand[usize::from(i)];
            name(Item {
                def: h.def,
                sharp: h.sharp,
            })
        };
        let foe = |i: u8| {
            let f = run.fight.foes.get(usize::from(i));
            f.map_or(String::new(), |f| {
                format!(" -> {} {}", lib.foe(f.def).name, f.body.health)
            })
        };
        let what = match (run.phase, action) {
            (_, Action::Play { card, at }) => format!("{}{}", held(card), foe(at)),
            (_, Action::Pick(i)) => format!("pick {}", held(i)),
            (Phase::Plan(i), Action::Plan(m)) => {
                let f = &run.fight.foes[usize::from(i)];
                let def = lib.foe(f.def);
                format!("{} plans {}", def.name, def.moves[usize::from(m)].name)
            }
            (Phase::Loot, Action::Take(i)) => format!("take {}", name(run.loot[usize::from(i)])),
            (Phase::Grand, Action::Take(i)) => {
                format!("take {}", lib.find(run.grand[usize::from(i)]).name)
            }
            (Phase::Map, Action::Go(c)) => {
                format!("go to {:?}", run.map[usize::from(run.row)][usize::from(c)])
            }
            (phase, Action::Card(i)) => format!("{phase:?}: {}", name(run.deck[usize::from(i)])),
            (Phase::Deal(d), Action::Choose(i)) => {
                let deal = &lib.deals[usize::from(d)];
                format!("{}: {}", deal.name, deal.offers[usize::from(i)].say)
            }
            (_, a) => format!("{a:?}"),
        };
        let at = if run.fighting() {
            format!(
                "turn {} air {} guard {}",
                run.fight.turn, run.fight.air, run.you.guard
            )
        } else {
            format!("room {} pearls {}", run.rooms, run.pearls)
        };
        lines.push(format!("{}/{} {at}: {what}", run.you.health, run.you.limit));
        run.apply(action, &mut ());
    }
    let finds: Vec<_> = run.finds.iter().map(|&f| &lib.find(f).name).collect();
    json!({"won": run.phase == Phase::Won, "rooms": run.rooms, "finds": finds, "moves": lines})
}

/// One run as the page plays it, with the moves that the analysis likes best. The
/// web checks play it again in the browser's build of the engine.
fn replay(iterations: usize, deals: usize, seed: u64) -> Result<Value> {
    let mut descent = Descent::new(Setup {
        seed,
        moves: vec![],
    })?;
    let mut ranking = Value::Null;
    loop {
        let phase = descent.plan(iterations)["view"]["phase"].take();
        if phase == "won" || phase == "lost" {
            break;
        }
        let mut comparison = descent.weigh(None)?;
        comparison.run(deals);
        ranking = comparison.view();
        descent.act(serde_json::from_value(
            ranking["moves"][0]["action"].clone(),
        )?)?;
    }
    Ok(json!({"moves": descent.moves(), "view": descent.view(), "ranking": ranking}))
}

pub fn run(args: &[String]) -> Result<Value> {
    let name = |i: usize, or: &'static str| args.get(i).map_or(or, String::as_str);
    let number =
        |i: usize, or: u64| -> Result<u64> { args.get(i).map_or(Ok(or), |s| Ok(s.parse()?)) };
    match name(0, "") {
        "runs" => Ok(runs(
            Bot::named(name(1, "instinct"))?,
            Bot::named(name(2, "instinct"))?,
            number(3, 200)?.max(1),
            number(4, 1)?,
        )),
        "gifts" => Ok(gifts(
            number(1, 400)?,
            number(2, 60)? as usize,
            number(3, 1)?,
        )),
        "watch" => Ok(watch(
            Bot::named(name(1, "instinct"))?,
            Bot::named(name(2, "instinct"))?,
            number(3, 1967)?,
        )),
        "replay" => replay(
            number(1, 25)? as usize,
            number(2, 20)? as usize,
            number(3, 1967)?,
        ),
        _ => bail!(
            "dive runs [DIVER] [CRAB] [RUNS] [SEED] | dive gifts [RUNS] [DEALS] [SEED] | dive watch [DIVER] [CRAB] [SEED] | dive replay [ITERATIONS] [DEALS] [SEED]"
        ),
    }
}
