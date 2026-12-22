//! Small JSON CLI. Native filesystem access lives here and in the two optional
//! benchmark adapters. The web worker shares exactly the same Study API.
use anyhow::{Context, Result, bail, ensure};
use deckapod::{Study, classic, dive, duel, import, riptide, tide};
use serde_json::{Value, json};
use std::{
    env,
    fs::{self, File},
    io::{self, Read},
    path::PathBuf,
    time::Instant,
};

const USAGE: &str = "deckapod demo | info | run [REQUEST.json] | selfplay [OPTIONS.json]
deckapod import BUILD cards.collectible.json > pool.json
deckapod replay GAME FRAME --data DIR
deckapod bench --data DIR
deckapod duel match | arena | tune
deckapod tide runs | watch | tune
deckapod riptide match | arena | tune | watch
deckapod dive runs | gifts | watch | replay

Source options
  --data DIR                       Local benchmark (or DECKAPOD_DATA)
  --pool ARCHIVE --decks LISTS     Imported cards and user-supplied ID lists
  Five-card draw, blackjack, cribbage and Mau-Mau need no files.

Run options
  --trials N   --seed N   --horizon N   --trace
  run reads one JSON object or an array from the file or standard input.
  demo compares a five-card draw hand. Results go to standard output.";

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        println!("{USAGE}");
        return Ok(());
    };
    if matches!(command.as_str(), "-h" | "--help" | "help") {
        println!("{USAGE}");
        return Ok(());
    }
    if command == "import" {
        let build = args.next().context("Specify the build number")?.parse()?;
        let path = args.next().context("Specify a local JSON file")?;
        ensure!(
            args.next().is_none(),
            "Expected only a build number and input file"
        );
        import::import(
            build,
            File::open(&path).with_context(|| format!("Reading {path}"))?,
            io::stdout().lock(),
        )?;
        return Ok(());
    }
    let lab = match command.as_str() {
        "duel" => Some(duel::lab::run as fn(&[String]) -> Result<Value>),
        "tide" => Some(tide::lab::run as _),
        "riptide" => Some(riptide::lab::run as _),
        "dive" => Some(dive::lab::run as _),
        _ => None,
    };
    if let Some(lab) = lab {
        println!("{}", lab(&args.collect::<Vec<_>>())?);
        return Ok(());
    }
    let mut data = env::var_os("DECKAPOD_DATA").map(PathBuf::from);
    let (mut pool, mut decks) = (None, None);
    let mut positional = vec![];
    let mut overrides = serde_json::Map::new();
    while let Some(arg) = args.next() {
        let mut next = || {
            args.next()
                .with_context(|| format!("Specify a value for {arg}"))
        };
        match arg.as_str() {
            "--data" => data = Some(next()?.into()),
            "--pool" => pool = Some(next()?),
            "--decks" => decks = Some(next()?),
            "--trace" => {
                overrides.insert("trace".into(), json!(true));
            }
            "--trials" | "--horizon" | "--seed" => {
                overrides.insert(arg[2..].into(), json!(next()?.parse::<u64>()?));
            }
            _ if arg.starts_with("--") => bail!("Unknown option {arg}"),
            _ => positional.push(arg),
        }
    }
    let start = Instant::now();
    let study = if command == "demo" {
        None
    } else {
        match (pool, decks) {
            (Some(p), Some(d)) => Some(Study::from_archive(File::open(p)?, File::open(d)?)?),
            (None, None) => data.as_deref().map(Study::benchmark).transpose()?,
            _ => bail!("Specify --pool and --decks together"),
        }
    };
    let load_ms = start.elapsed().as_secs_f64() * 1000.;
    let lab = || {
        study
            .as_ref()
            .context("Specify a classic game or load a study with --pool and --decks or --data")
    };
    let run = |mut q: Value| -> Result<Value> {
        q.as_object_mut()
            .context("Each request must be a JSON object")?
            .extend(overrides.clone());
        if q.get("game").is_some() {
            classic::run(q)
        } else {
            lab()?.run(q)
        }
    };
    let result = match command.as_str() {
        "info" => lab()?.info(),
        "demo" => run(json!({"game":"draw","hand":["9S","TD","JH","QS","QC"]}))?,
        "run" | "selfplay" => {
            ensure!(positional.len() <= 1, "Specify a single input");
            let mut input = String::new();
            if let Some(path) = positional.first().filter(|p| *p != "-") {
                input = fs::read_to_string(path)?;
            } else if command == "selfplay" && positional.is_empty() {
                input = "{}".to_owned();
            } else {
                io::stdin().read_to_string(&mut input)?;
            }
            let eval = |mut q: Value| -> Result<Value> {
                if command == "selfplay" {
                    q.as_object_mut()
                        .context("Supply an object")?
                        .insert("selfplay".into(), json!(true));
                }
                run(q)
            };
            match serde_json::from_str(&input)? {
                Value::Array(qs) => Value::Array(qs.into_iter().map(eval).collect::<Result<_>>()?),
                q => eval(q)?,
            }
        }
        "replay" | "bench" => {
            let path = data
                .context("Provide --data DIR for saved positions")?
                .join("play/games.jsonl");
            let mut positions = vec![];
            let filter = if command == "replay" {
                ensure!(positional.len() == 2, "Specify GAME FRAME");
                Some((positional[0].parse::<u64>()?, positional[1].parse::<u64>()?))
            } else {
                None
            };
            for line in fs::read_to_string(path)?.lines() {
                let game: Value = serde_json::from_str(line)?;
                let n = game["n"].as_u64().context("Missing game number")?;
                for item in game["decisions"].as_array().into_iter().flatten() {
                    let frame = item["frame"].as_u64().context("Missing frame")?;
                    if filter.map_or(item["q"]["lines"].is_array(), |f| f == (n, frame)) {
                        positions.push((n, frame, item["q"].clone()));
                    }
                }
            }
            ensure!(!positions.is_empty(), "No matching recorded positions");
            if filter.is_some() {
                run(positions.remove(0).2)?
            } else {
                let tick = Instant::now();
                let (mut trials, mut lines, mut continuations) = (0, 0, 0);
                let mut results = vec![];
                for (n, frame, q) in positions {
                    let report = run(q).with_context(|| format!("Game {n}, frame {frame}"))?;
                    let rows = report["rows"].as_array().context("Expected comparison")?;
                    let count = report["trials"].as_u64().unwrap();
                    trials += count;
                    lines += rows.len();
                    continuations += count * rows.len() as u64;
                    results.push(json!({"game":n,"frame":frame,"best":rows[0]["line"],"score":rows[0]["score"]}));
                }
                let seconds = tick.elapsed().as_secs_f64();
                json!({"load_ms":load_ms,"analysis_ms":seconds*1000.,"positions":results.len(),
                    "lines":lines,"trials":trials,"continuations":continuations,
                    "per_second":continuations as f64/seconds,"results":results})
            }
        }
        _ => bail!("Unknown command {command}\n{USAGE}"),
    };
    serde_json::to_writer(io::stdout().lock(), &result)?;
    println!();
    Ok(())
}
