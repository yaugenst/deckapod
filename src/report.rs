//! Observed outcomes stay separate from the score used for paired comparison.
//! Draws and positions still open at the horizon both earn half a point.
use crate::{
    Study,
    belief::Belief,
    catalog::{CardId, Catalog},
    engine::{Event, Fidelity, World},
    opening::{Keep, keep_slots},
    paired::{self, Sample},
    plans,
    request::{Request, alias},
    state::*,
};
use Side::Us;
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

fn watch(cat: &Catalog, belief: &Belief, q: &Request) -> Result<Value> {
    let mut result = vec![];
    for key in &q.watch {
        let k = cat.resolve(key)?;
        let n =
            q.n.context("Provide natural hand size n for watch probabilities")?;
        ensure!(n <= HAND, "More than ten cards in hand");
        result.push(
            json!({"card":cat[k].key,"hand":belief.chance(k,n),"after_draw":belief.chance(k,n+1)}),
        );
    }
    Ok(Value::Array(result))
}

pub(crate) fn read(study: &Study, q: &Request) -> Result<Value> {
    let (b, _) = q.belief(study)?;
    let mut answer = json!({"mode":"read","matches":b.matches,"families":b.families,
        "warnings":b.warnings,"watch":watch(&study.cat,&b,q)?});
    if let Some(offer) = &q.offer {
        ensure!(
            (3..=4).contains(&offer.len()),
            "Provide three or four opening cards"
        );
        let ids = offer
            .iter()
            .map(|name| alias(&study.cat, name))
            .collect::<Result<Vec<_>>>()?;
        let slots = keep_slots(&study.cat, &ids, q.vs, Keep::Curve);
        answer["keep"] = json!(slots.into_iter().map(|i| i + 1).collect::<Vec<_>>());
    }
    Ok(answer)
}

pub(crate) fn snapshot(w: &World<'_>) -> Value {
    let players = BOTH.map(|s| {
        let p = &w[s];
        let board: Vec<_> = p
            .board
            .iter()
            .map(|u| {
                json!({
                    "id":u.id,"card":w.cat[u.card.def].key,"attack":u.card.attack,"hp":u.hp,
                    "tags":u.card.tags.iter_names().map(|(name,_)|name).collect::<Vec<_>>()
                })
            })
            .collect();
        json!({"side":s,"hp":p.hp,"armor":p.armor,"corpses":p.corpses,"husk":p.husk,
            "hand":w.players[s as usize].hand.len(),"board":board})
    });
    json!(players)
}

#[derive(Default, Serialize)]
pub(crate) struct Immediate {
    pub win_now: usize,
    pub dead_on_reply: usize,
    pub cleared: usize,
    pub win_by_next: usize,
}
pub(crate) struct Trial {
    outcome: Outcome,
    immediate: Option<Immediate>,
    replies: Vec<CardId>,
    gaps: Vec<(CardId, Fidelity)>,
    trace: Option<Vec<Event>>,
    after: Option<Value>,
}
pub(crate) fn sample(
    w: World<'_>,
    immediate: Option<Immediate>,
    after: Option<Value>,
) -> Sample<Trial> {
    Sample {
        score: 0.5 + 0.5 * f64::from(w.outcome.signed()),
        detail: Trial {
            outcome: w.outcome,
            immediate,
            replies: w.replies,
            gaps: w.gaps,
            trace: w.trace,
            after,
        },
    }
}

#[derive(Serialize, Default)]
struct Record {
    wins: usize,
    losses: usize,
    draws: usize,
    open: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    first: Option<Immediate>,
    estimated: usize,
    omitted: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    trace: Option<Vec<Event>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<Value>,
    #[serde(skip)]
    issues: BTreeMap<(CardId, Fidelity), usize>,
    #[serde(skip)]
    replies: BTreeMap<CardId, usize>,
}

impl Record {
    fn add(&mut self, trial: Trial) {
        match trial.outcome {
            Outcome::Win => self.wins += 1,
            Outcome::Loss => self.losses += 1,
            Outcome::Open => self.open += 1,
            Outcome::Draw => self.draws += 1,
        }
        if let Some(f) = trial.immediate {
            let first = self.first.get_or_insert_with(Default::default);
            first.win_now += f.win_now;
            first.dead_on_reply += f.dead_on_reply;
            first.cleared += f.cleared;
            first.win_by_next += f.win_by_next;
        }
        if trial.trace.is_some() {
            self.trace = trial.trace;
            self.after = trial.after;
        }
        self.estimated += usize::from(trial.gaps.iter().any(|&(_, g)| g == Fidelity::Estimated));
        self.omitted += usize::from(trial.gaps.iter().any(|&(_, g)| g == Fidelity::Omitted));
        for key in trial.gaps {
            *self.issues.entry(key).or_default() += 1;
        }
        for k in trial.replies {
            *self.replies.entry(k).or_default() += 1;
        }
    }
    fn value(&self, cat: &Catalog) -> Value {
        let mut v = json!(self);
        let mut issues: Vec<_> = self.issues.iter().collect();
        issues.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
        v["gaps"]=Value::Array(issues.into_iter().map(|(&(k,g),count)|
            json!({"card":cat[k].key,"count":count,"kind":if g==Fidelity::Estimated {"estimated"}else{"omitted"}})).collect());
        if self.first.is_some() {
            let mut replies: Vec<_> = self.replies.iter().collect();
            replies.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
            v["replies"] = Value::Array(
                replies
                    .into_iter()
                    .take(8)
                    .map(|(&k, n)| json!({"card":cat[k].key,"count":n}))
                    .collect(),
            );
        }
        v
    }
}

pub(crate) struct Summary(paired::Ranking<Record>);

impl Summary {
    pub fn new(names: impl Iterator<Item = (String, String)>) -> Self {
        Self(paired::Ranking::new(names))
    }

    pub fn add(&mut self, row: Vec<Sample<Trial>>) {
        self.0.add(row, Record::add);
    }

    pub fn finish(self, cat: &Catalog, seed: u64, trials: usize, horizon: usize) -> Value {
        self.0.finish(seed, trials, horizon, |r| r.value(cat))
    }
}

pub(crate) fn compare(study: &Study, q: &Request) -> Result<Value> {
    let position = q.position(study)?;
    let view = position.base.view();
    let lines = q.lines.clone().unwrap_or_else(|| plans::propose(view));
    ensure!(
        (1..=16).contains(&lines.len())
            && lines.iter().collect::<HashSet<_>>().len() == lines.len(),
        "Supply one to sixteen distinct lines"
    );
    let trials = q.trials.unwrap_or((256 / lines.len()).max(32));
    let horizon = q.horizon.unwrap_or(6);
    ensure!(
        (1..=100_000).contains(&trials) && horizon <= 30,
        "Trials must be 1..100000 and horizon 0..30"
    );
    let plans = lines
        .iter()
        .map(|line| plans::parse(view, line).with_context(|| format!("Invalid line {line:?}")))
        .collect::<Result<Vec<_>>>()?;
    let mut summary = Summary::new(lines.into_iter().zip(plans.iter().map(|p| p.label.clone())));
    paired::visit(
        &plans,
        q.seed,
        trials,
        |seed| {
            let mut w = position.deal(seed)?;
            if q.trace && seed == q.seed {
                w.trace = Some(vec![]);
            }
            Ok(w)
        },
        |mut w, plan| {
            plans::play(&mut w, plan, q.style)
                .with_context(|| format!("Check line {}", plan.label))?;
            let after = w.trace.as_ref().map(|_| snapshot(&w));
            let present = !w[Us].board.is_empty();
            let mut f = Immediate {
                win_now: usize::from(w.outcome == Outcome::Win),
                ..Immediate::default()
            };
            for i in 0..horizon {
                if w.outcome != Outcome::Open {
                    break;
                }
                w.record_replies = i == 0;
                w.begin();
                plans::finish(&mut w, q.opponent, false)?;
                w.record_replies = false;
                if i == 0 {
                    f.dead_on_reply = usize::from(w[Us].hp.0 <= 0);
                    f.cleared = usize::from(present && w[Us].board.is_empty());
                }
                if w.outcome == Outcome::Open {
                    w.begin();
                    plans::finish(&mut w, q.style, false)?;
                }
                if i == 0 {
                    f.win_by_next = usize::from(w.outcome == Outcome::Win);
                }
            }
            f.win_by_next = f.win_by_next.max(f.win_now);
            Ok(sample(w, Some(f), after))
        },
        |row| summary.add(row),
    )?;
    let mut answer = summary.finish(&study.cat, q.seed, trials, horizon);
    answer["mode"] = json!("position");
    answer["warnings"] = json!(position.warnings);
    answer["matches"] = json!(position.belief.matches);
    answer["families"] = json!(position.belief.families);
    answer["watch"] = watch(&study.cat, &position.belief, q)?;
    if q.trace {
        answer["before"] = snapshot(&position.base);
        // Keep displayed costs and legality in sync with the same acting view
        // used by the policy. No sampled opponent hand enters this report.
        answer["held"] = Value::Array(view.hand.iter().map(|h|{
            let c = h.card;
            let d = &view.cat[c.def];
            json!({"card":d.key,"type":d.kind,"cost":view.cost(c),"playable":view.playable(c),
                "attack":c.attack,"health":c.health,"tags":c.tags.iter_names().map(|(name,_)|name).collect::<Vec<_>>()})
        }).collect());
    }
    Ok(answer)
}
