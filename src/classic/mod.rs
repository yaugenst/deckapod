//! Mau-Mau is a full game with its own module. The others are independent,
//! one-decision studies on a 52-card deck. Rules choose their
//! own plans, evaluation and private card consumption. The trial runner deals
//! once for each seed and presents the same hidden order to every plan.
mod blackjack;
mod cribbage;
mod draw;
pub(crate) mod maumau;

use crate::paired::{self, Ranking, Sample};
use anyhow::{Context, Result, bail, ensure};
use rand::{RngCore, SeedableRng, rngs::StdRng, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fmt, str::FromStr};

const RANKS: &[u8] = b"A23456789TJQK";
const SUITS: &[u8] = b"CDHS";
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
struct Card {
    rank: u8,
    suit: u8,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}",
            RANKS[usize::from(self.rank - 1)] as char,
            SUITS[usize::from(self.suit)] as char
        )
    }
}
impl FromStr for Card {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        let key = s.trim().to_ascii_uppercase();
        let rank = match key.as_bytes() {
            [r, _] => {
                1 + RANKS
                    .iter()
                    .position(|v| v == r)
                    .context("Use a rank from A23456789TJQK")? as u8
            }
            [b'1', b'0', _] => 10,
            _ => bail!("Use a card code like AS, 4D or TH"),
        };
        let suit = SUITS
            .iter()
            .position(|v| Some(v) == key.as_bytes().last())
            .context("Use a suit from CDHS")? as u8;
        Ok(Self { rank, suit })
    }
}

fn codes(cards: impl IntoIterator<Item = Card>) -> Vec<String> {
    cards.into_iter().map(|c| c.to_string()).collect()
}

/// One finished trial as cards on a table, so a front end can lay it out
/// without parsing the trace.
#[derive(Serialize)]
struct Deal {
    piles: Vec<Pile>,
    result: String,
}

#[derive(Serialize)]
struct Pile {
    name: &'static str,
    cards: Vec<String>,
    note: String,
}

impl Pile {
    fn new(name: &'static str, cards: impl IntoIterator<Item = Card>, note: impl ToString) -> Self {
        Self {
            name,
            cards: codes(cards),
            note: note.to_string(),
        }
    }
}

#[derive(Default)]
struct ResultRow {
    score: f64,
    trace: Vec<String>,
    deal: Option<Deal>,
    hand: f64,
    crib: f64,
    heels: f64,
}

trait Game: Sync {
    type Plan: Sync;
    fn plans(&self) -> Vec<(Self::Plan, String, String)>;
    fn play(&self, plan: &Self::Plan, unseen: &[Card], trace: bool) -> ResultRow;
}

#[derive(Deserialize)]
struct Request {
    #[serde(flatten)]
    game: Decision,
    hand: Option<Vec<String>>,
    seed: Option<u64>,
    trials: Option<usize>,
    #[serde(default)]
    trace: bool,
}

#[derive(Deserialize)]
#[serde(tag = "game", rename_all = "lowercase", deny_unknown_fields)]
enum Decision {
    Blackjack {
        dealer: Option<String>,
        #[serde(default, rename = "hitSoft17")]
        hit_soft: bool,
    },
    Draw {},
    Cribbage {
        #[serde(default)]
        own: bool,
        #[serde(default)]
        exact: bool,
    },
}

#[derive(Default)]
struct Record {
    wins: usize,
    losses: usize,
    draws: usize,
    trace: Vec<String>,
    deal: Option<Deal>,
    /// The score of that deal.
    dealt: f64,
    hand: f64,
    crib: f64,
    heels: f64,
}

fn evaluate<G: Game>(game: &G, deck: &[Card], q: &Request, seed: u64) -> Result<Value> {
    let points = matches!(q.game, Decision::Cribbage { .. });
    let exact = matches!(q.game, Decision::Cribbage { exact: true, .. });
    let mut cases = Vec::new();
    if exact {
        // The crib pair is unordered. The starter is distinct. Every such
        // triple has the same weight under the uniform discard assumption.
        for (i, &a) in deck.iter().enumerate() {
            for &b in &deck[..i] {
                for &cut in deck {
                    if cut != a && cut != b {
                        cases.push([a, b, cut]);
                    }
                }
            }
        }
    }
    let trials = if exact {
        cases.len()
    } else {
        q.trials.unwrap_or(512)
    };
    ensure!((1..=100_000).contains(&trials), "Use 1 to 100000 trials");
    let (plans, names): (Vec<_>, Vec<_>) = game
        .plans()
        .into_iter()
        .map(|(plan, k, label)| (plan, (k, label)))
        .unzip();
    let mut ranking = Ranking::<Record>::new(names.into_iter());
    paired::visit(
        &plans,
        seed,
        trials,
        |trial| {
            let unseen = if exact {
                cases[trial.wrapping_sub(seed) as usize].to_vec()
            } else {
                let mut cards = deck.to_vec();
                cards.shuffle(&mut StdRng::seed_from_u64(trial));
                cards
            };
            Ok((unseen, q.trace && seed == trial))
        },
        |(unseen, trace), plan| {
            let detail = game.play(plan, &unseen, trace);
            Ok(Sample {
                score: detail.score,
                detail,
            })
        },
        |row| {
            ranking.add(row, |r, detail| {
                if points {
                    r.hand += detail.hand;
                    r.crib += detail.crib;
                    r.heels += detail.heels;
                } else if detail.score == 1. {
                    r.wins += 1;
                } else if detail.score == 0. {
                    r.losses += 1;
                } else {
                    r.draws += 1;
                }
                if !detail.trace.is_empty() {
                    r.trace = detail.trace;
                    r.deal = detail.deal;
                    r.dealt = detail.score;
                }
            })
        },
    )?;
    let n = trials as f64;
    let mut report = ranking.finish(seed, trials, 1, |r| {
        let mut v = if points {
            json!({"hand":r.hand/n,"crib":r.crib/n,"heels":r.heels/n})
        } else {
            json!({"wins":r.wins,"losses":r.losses,"draws":r.draws,"open":0})
        };
        if q.trace {
            v["trace"] = json!(r.trace);
            v["deal"] = json!(r.deal);
            v["deal"]["score"] = json!(r.dealt);
        }
        v
    });
    report["exact"] = json!(exact);
    if exact {
        for row in report["rows"].as_array_mut().unwrap() {
            if let Some(delta) = row.get_mut("vs_best") {
                delta["margin"] = json!(0.);
            }
        }
    }
    Ok(report)
}

fn take(deck: &mut Vec<Card>, code: &str) -> Result<Card> {
    let card = code
        .parse::<Card>()
        .with_context(|| format!("Check card {code:?}"))?;
    let i = deck
        .iter()
        .position(|&k| k == card)
        .with_context(|| format!("Duplicate card {card}"))?;
    Ok(deck.remove(i))
}

/// Run one of the classic decision models with no external library or decks.
/// Card codes use A23456789TJQK and CDHS. Omitting the hand deals one.
pub fn run(input: Value) -> Result<Value> {
    if input["game"] == "maumau" {
        return maumau::run(input);
    }
    let q: Request = serde_json::from_value(input)?;
    let seed = q.seed.unwrap_or(1967);
    let mut deck: Vec<_> = (0..4)
        .flat_map(|suit| (1..=13).map(move |rank| Card { rank, suit }))
        .collect();
    let mut visible_rng = StdRng::seed_from_u64(seed);
    let mut visible = StdRng::seed_from_u64(visible_rng.next_u64());
    let up = if let Decision::Blackjack {
        dealer: Some(ref s),
        ..
    } = q.game
    {
        Some(take(&mut deck, s)?)
    } else {
        None
    };
    let size = match q.game {
        Decision::Blackjack { .. } => 2,
        Decision::Draw {} => 5,
        Decision::Cribbage { .. } => 6,
    };
    let hand: Vec<_> = if let Some(spec) = &q.hand {
        spec.iter()
            .map(|s| take(&mut deck, s))
            .collect::<Result<_>>()?
    } else {
        deck.shuffle(&mut visible);
        deck.split_off(deck.len() - size)
    };
    let up = match q.game {
        Decision::Blackjack { .. } if up.is_none() => {
            deck.shuffle(&mut visible);
            deck.pop()
        }
        _ => up,
    };
    // Re-entering a generated hand with its seed must replay every hidden deal.
    deck.sort_unstable_by_key(|card| (card.suit, card.rank));
    let (mode, mut result) = match q.game {
        Decision::Blackjack { hit_soft, .. } => {
            ensure!(
                (2..=11).contains(&hand.len()) && blackjack::total(&hand) <= 21,
                "Use two or more cards with a total of 21 or less"
            );
            let up = up.unwrap();
            let mut v = evaluate(
                &blackjack::Blackjack {
                    hand: hand.clone(),
                    up,
                    hit_soft,
                },
                &deck,
                &q,
                seed,
            )?;
            v["dealer"] = json!(up.to_string());
            v["hitSoft17"] = json!(hit_soft);
            v["total"] = json!(blackjack::total(&hand));
            ("blackjack", v)
        }
        Decision::Draw {} => {
            let hand = hand
                .as_slice()
                .try_into()
                .context("Specify five cards for draw poker")?;
            let mut v = evaluate(&draw::Draw { hand }, &deck, &q, seed)?;
            v["category"] = json!(draw::category(hand));
            ("draw", v)
        }
        Decision::Cribbage { own, .. } => {
            let hand = hand
                .as_slice()
                .try_into()
                .context("Specify six cards for cribbage")?;
            let mut v = evaluate(&cribbage::Cribbage { hand, own }, &deck, &q, seed)?;
            v["own"] = json!(own);
            ("cribbage", v)
        }
    };
    result["mode"] = json!(mode);
    result["hand"] = json!(codes(hand));
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_visible_cards_and_seed() -> Result<()> {
        for game in ["blackjack", "draw", "cribbage"] {
            let mut input = json!({"game":game,"seed":142,"trials":32,"trace":true});
            let report = run(input.clone())?;
            input["hand"] = report["hand"].clone();
            if game == "blackjack" {
                input["dealer"] = report["dealer"].clone();
            }
            assert_eq!(report, run(input)?);
        }
        Ok(())
    }
    #[test]
    fn rejects_impossible_or_foreign_options() {
        for q in [
            json!({"game":"draw","dealer":"JD"}),
            json!({"game":"draw","hand":["AD","QS","AS","AS","2H"]}),
            json!({"game":"blackjack","hand":["9H","10D"],"dealer":"td"}),
            json!({"game":"cribbage","trials":0}),
        ] {
            assert!(run(q).is_err());
        }
    }
}
