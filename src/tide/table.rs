//! A run between a person and the page, and the computer's own run beside it.
//! Everything that leaves here is JSON without the order of the deck.
use super::{brain::Mind, cards::*, weigh::Weighing, *};
use crate::search::{Game, instinctive};
use anyhow::{Result, ensure};
use rand::{SeedableRng, rngs::StdRng};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub seed: u64,
    /// Every step so far, to resume a saved run.
    #[serde(default)]
    pub moves: Vec<Action>,
}
impl Setup {
    /// Replay the steps, keeping the position before each of them.
    fn replay(self) -> Result<(Run, Vec<(Run, Action)>)> {
        let mut run = Run::new(Library::standard(), self.seed);
        let mut steps = vec![];
        for action in self.moves {
            ensure!(run.legal(action), "This run cannot be resumed");
            steps.push((run, action));
            run.apply(action, &mut ());
        }
        Ok((run, steps))
    }
}

/// "TH", as the other games write cards.
fn code(card: Card) -> String {
    let rank = b"23456789TJQKA"[usize::from(card.rank) - 2] as char;
    format!("{rank}{}", ['C', 'S', 'D', 'H'][card.suit as usize])
}
fn show(card: Card) -> Value {
    json!({"card": code(card), "coat": card.coat})
}

/// Names and texts. The page asks once and refers to them by number.
pub fn library() -> Value {
    let lib = Library::standard();
    let shells: Vec<_> = (lib.shells.iter())
        .map(|s| {
            json!({"id": s.id, "name": s.name, "rarity": s.rarity, "cost": s.cost, "look": s.look,
                "text": text::shell(s, s.grown)})
        })
        .collect();
    let bottles: Vec<_> = (lib.bottles.iter())
        .map(|b| {
            let coat = match b.pour {
                Pour::Coat(coat) => Some(coat),
                _ => None,
            };
            let dye = match b.pour {
                Pour::Dye(suit) => Some(suit),
                _ => None,
            };
            json!({"id": b.id, "name": b.name, "cards": b.cards, "text": text::bottle(b), "coat": coat, "dye": dye})
        })
        .collect();
    let guests: Vec<_> = (lib.guests.iter())
        .map(|g| json!({"id": g.id, "name": g.name, "text": text::guest(g, None)}))
        .collect();
    let kinds: Vec<_> = (ALL.iter().zip(&lib.worth))
        .map(|(&kind, w)| {
            json!({"id": kind, "name": text::kind(kind), "points": w.points, "mult": w.mult, "star": w.star})
        })
        .collect();
    let coats = [
        Coat::Sandy,
        Coat::Coral,
        Coat::Glass,
        Coat::Anchor,
        Coat::Gilded,
        Coat::Foamy,
        Coat::Echo,
    ];
    let coats: Vec<_> = (coats.iter())
        .map(|&c| json!({"id": c, "name": text::coat_name(c), "text": text::coat(c)}))
        .collect();
    json!({"shells": shells, "bottles": bottles, "guests": guests, "kinds": kinds, "coats": coats,
        "tides": lib.tides(), "shelf": SHELF, "kit": KIT})
}

fn ware(ware: Ware) -> Value {
    match ware {
        Ware::Shell(i) => json!({"shell": i}),
        Ware::Star(kind) => json!({"star": kind}),
        Ware::Bottle(i) => json!({"bottle": i}),
    }
}

/// A move in words the page can use, also when the table has long moved on.
fn describe(run: &Run, action: Action) -> Value {
    let cards = |cards: u16| places(cards).map(|i| show(run.hand[i])).collect::<Vec<_>>();
    let mut out = match action {
        Action::Play(played) => {
            let tally = run.scene().tally(played, &mut ());
            json!({"cards": cards(played), "kind": tally.kind, "total": tally.total()})
        }
        Action::Discard(gone) => json!({"cards": cards(gone)}),
        Action::Pour { bottle, cards: on } => {
            json!({"bottle": run.kit[usize::from(bottle)], "cards": cards(on)})
        }
        Action::Buy(at) => {
            let (what, price) = run.offers[usize::from(at)];
            let mut out = ware(what);
            out["price"] = price.into();
            out
        }
        Action::Sell(at) => json!({"shell": run.shelf[usize::from(at)].shell}),
        Action::Shift { from, to } => {
            json!({"shell": run.shelf[usize::from(from)].shell, "to": to})
        }
        Action::Reroll => json!({"price": run.reroll_price()}),
        Action::Leave => json!({}),
    };
    out["action"] = json!(action);
    out
}

pub struct Voyage {
    run: Run,
    steps: Vec<(Run, Action)>,
}

impl Voyage {
    pub fn new(setup: Setup) -> Result<Self> {
        let (run, steps) = setup.replay()?;
        Ok(Self { run, steps })
    }

    pub fn view(&self) -> Value {
        let run = &self.run;
        let lib = run.lib;
        let hand: Vec<_> = (run.hand.iter())
            .map(|&c| {
                let mut out = show(c);
                out["id"] = c.id.into();
                out["blank"] = run.blank(c).into();
                out
            })
            .collect();
        let shelf: Vec<_> = (run.shelf.iter().enumerate())
            .map(|(i, m)| {
                let shell = run.shell(i);
                json!({"shell": m.shell, "text": text::shell(shell, m.grown.into()), "price": run.price(i),
                    "grown": m.grown, "shut": run.pinched == Some(i as u8)})
            })
            .collect();
        let offers: Vec<_> = (run.offers.iter().enumerate())
            .map(|(i, &(what, price))| {
                let mut out = ware(what);
                out["price"] = price.into();
                out["legal"] = run.legal(Action::Buy(i as u8)).into();
                out
            })
            .collect();
        // What is left to draw, but not in which order.
        let mut left = [[0u8; 13]; 4];
        for c in run.deck.iter() {
            left[c.suit as usize][usize::from(c.rank) - 2] += 1;
        }
        // At the stall you plan the next tide, so its hands are what counts.
        let (hands, discards) = match run.phase {
            Phase::Stall => run.allowance(),
            _ => (run.hands, run.discards),
        };
        let guest = &lib.guests[usize::from(run.guest)];
        let tonight = 3 * run.night();
        let heights: Vec<_> = (0..3).map(|i| run.height(tonight + i)).collect();
        json!({
            "phase": run.phase, "tide": run.tide, "score": run.score, "target": run.target(),
            "heights": heights, "hands": hands, "discards": discards, "pearls": run.pearls,
            "hand": hand, "size": run.hand_size(), "left": left, "deck": run.deck.len(),
            "owned": run.owned().count(), "shelf": shelf, "kit": *run.kit, "offers": offers,
            "reroll": {"price": run.reroll_price(), "legal": run.legal(Action::Reroll)},
            "levels": run.levels, "played": run.played,
            "used": ALL.iter().filter(|&&k| run.used & 1 << k as u16 != 0).collect::<Vec<_>>(),
            "guest": {"guest": run.guest, "here": run.visitor().is_some(), "text": text::guest(guest, Some(run.ink))},
            "steps": self.steps.len(),
        })
    }

    /// What the picked cards make. The page asks with every click.
    pub fn preview(&self, cards: u16) -> Value {
        let run = &self.run;
        let play = Action::Play(cards);
        if cards == 0 || u32::from(cards) >> run.hand.len() != 0 || run.phase != Phase::Tide {
            return Value::Null;
        }
        let mut log = vec![];
        let tally = run.scene().tally(cards, &mut log);
        let Some(Event::Hand { points, mult, .. }) = log.first() else {
            return Value::Null;
        };
        let stale = run.visitor().is_some_and(|g| g.once) && run.used & 1 << tally.kind as u16 != 0;
        json!({"kind": tally.kind, "level": run.levels[tally.kind as usize], "points": points, "mult": mult,
            "scoring": places(tally.scoring).map(|i| run.hand[i].id).collect::<Vec<_>>(),
            "stale": stale, "play": run.legal(play), "discard": run.legal(Action::Discard(cards))})
    }

    pub fn act(&mut self, action: Action) -> Result<Value> {
        ensure!(self.run.legal(action), "That move is not available");
        let mut events = vec![];
        self.steps.push((self.run, action));
        let shown = describe(&self.run, action);
        self.run.apply(action, &mut events);
        Ok(json!({"move": shown, "events": events, "view": self.view()}))
    }

    /// Compare the moves of a decision, by default the one you face.
    pub fn weigh(&self, step: Option<usize>) -> Result<Comparison> {
        let (run, played) = match step {
            Some(step) => {
                let step = self.steps.get(step);
                let &(run, action) =
                    step.ok_or_else(|| anyhow::anyhow!("There is no such move"))?;
                (run, Some(action))
            }
            None => (self.run, None),
        };
        let open = matches!(run.phase, Phase::Tide | Phase::Stall);
        ensure!(open, "The run is over");
        // Not the seed of the run, which would give the real cards away.
        let seed = mix(run.seed ^ 0x7469_6465) ^ self.steps.len() as u64;
        Ok(Comparison {
            weighing: Weighing::new(run, played, seed),
            played,
        })
    }

    /// The steps so far with what they were, for a list of moves.
    pub fn story(&self) -> Value {
        let steps = self.steps.iter().map(|(run, action)| {
            let mut out = describe(run, *action);
            out["tide"] = run.tide.into();
            out
        });
        steps.collect()
    }
}

pub struct Comparison {
    weighing: Weighing,
    played: Option<Action>,
}
impl Comparison {
    pub fn run(&mut self, deals: usize) {
        self.weighing.run(deals);
    }
    pub fn view(&self) -> Value {
        let run = &self.weighing.run;
        let rows: Vec<_> = (self.weighing.verdicts().iter())
            .map(|v| {
                let mut out = describe(run, v.action);
                out["tides"] = v.tides.into();
                out["beats"] = v.beats.into();
                out["cost"] = v.cost.into();
                out["margin"] = v.margin.into();
                out["played"] = (self.played == Some(v.action)).into();
                out
            })
            .collect();
        json!({"phase": run.phase, "tide": run.tide, "deals": self.weighing.deals(), "moves": rows})
    }
}

/// The computer at its own table, with the same seed.
pub struct Rival {
    mind: Mind,
    /// Playouts for each decision. None plays by instinct.
    thought: Option<usize>,
    rng: StdRng,
    moves: Vec<Action>,
    /// How each tide went.
    results: Vec<Value>,
}

/// How far instinct alone may stray from what it likes best.
const LOOSE: f32 = 1.;

impl Rival {
    pub fn new(setup: Setup, thought: usize) -> Result<Self> {
        let seed = setup.seed;
        let moves = setup.moves.clone();
        let (run, steps) = setup.replay()?;
        let mut rival = Self {
            mind: Mind::new(run),
            thought: (thought > 0).then_some(thought),
            rng: StdRng::seed_from_u64(!seed ^ moves.len() as u64),
            moves,
            results: vec![],
        };
        let mut after = run;
        for (before, action) in steps.into_iter().rev() {
            rival.record(&before, action, &after);
            after = before;
        }
        rival.results.reverse();
        Ok(rival)
    }

    /// Remember a hand that decided a tide.
    fn record(&mut self, before: &Run, action: Action, after: &Run) {
        let done = before.phase == Phase::Tide && after.phase != Phase::Tide;
        if let (true, Action::Play(cards)) = (done, action) {
            let tally = before.scene().tally(cards, &mut ());
            self.results.push(json!({
                "tide": before.tide, "beaten": after.phase != Phase::Lost, "score": after.score,
                "target": before.target(), "hands": after.hands, "last": tally.total(), "kind": tally.kind,
            }));
        }
    }

    /// Make one decision. False once its run is over.
    pub fn step(&mut self) -> bool {
        if self.mind.actor().is_none() {
            return false;
        }
        let mut actions = vec![];
        self.mind.actions(&mut actions);
        let action = match self.thought {
            _ if actions.len() == 1 => actions[0],
            Some(playouts) => {
                let salt = mix(self.mind.run.seed ^ 0x6372_6162) ^ self.moves.len() as u64;
                Weighing::new(self.mind.run, None, salt).decide(playouts)
            }
            None => actions[instinctive(&self.mind, &actions, LOOSE, &mut vec![], &mut self.rng)],
        };
        let before = self.mind.run;
        self.mind.apply(action);
        self.moves.push(action);
        let after = self.mind.run;
        self.record(&before, action, &after);
        true
    }

    pub fn tide(&self) -> u8 {
        self.mind.run.tide
    }
    pub fn view(&self) -> Value {
        let run = &self.mind.run;
        json!({"phase": run.phase, "tide": run.tide, "pearls": run.pearls, "results": self.results,
            "shelf": run.shelf.iter().map(|m| m.shell).collect::<Vec<_>>(), "moves": self.moves})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_run_resumes_exactly_and_its_moves_can_be_judged() -> Result<()> {
        let setup = |moves| Setup { seed: 4, moves };
        let mut rival = Rival::new(setup(vec![]), 0)?;
        while rival.step() {}
        let view = rival.view();
        let results = view["results"].as_array().unwrap();
        let lost = usize::from(view["phase"] == "lost");
        assert_eq!(results.len(), usize::from(rival.tide()) + lost);
        // The same moves lead to the same place at the other table.
        let mut own = Voyage::new(setup(vec![]))?;
        for &action in &rival.moves {
            own.act(action)?;
        }
        let again = Voyage::new(setup(rival.moves.clone()))?;
        assert_eq!(own.view(), again.view());
        assert_eq!(own.view()["phase"], view["phase"]);
        assert_eq!(Rival::new(setup(rival.moves.clone()), 0)?.view(), view);
        assert!(own.act(Action::Leave).is_err() && own.weigh(None).is_err());
        assert!(Voyage::new(setup(vec![Action::Leave])).is_err());
        for step in [0, own.steps.len() / 2, own.steps.len() - 1] {
            let mut c = own.weigh(Some(step))?;
            c.run(5);
            c.run(5);
            let view = c.view();
            let moves = view["moves"].as_array().unwrap();
            assert_eq!(view["deals"], 10);
            assert_eq!(moves.iter().filter(|m| m["played"] == true).count(), 1);
            assert_eq!(moves[0]["cost"], 0.);
            assert!(moves.iter().all(|m| m["cost"].as_f64() >= Some(0.)));
        }
        Ok(())
    }

    #[test]
    fn a_preview_shows_the_hand_before_it_is_played() -> Result<()> {
        let mut own = Voyage::new(Setup {
            seed: 2,
            moves: vec![],
        })?;
        assert_eq!(own.preview(0), Value::Null);
        let shown = own.preview(0b111);
        let done = own.act(Action::Play(0b111))?;
        assert_eq!(done["events"][0]["kind"], shown["kind"]);
        assert_eq!(done["events"][0]["points"], shown["points"]);
        // Nothing the page gets says in which order cards will come.
        assert!(done["view"].get("seed").is_none());
        assert_eq!(done["view"]["left"].as_array().unwrap().len(), 4);
        Ok(())
    }
}
