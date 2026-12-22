//! A dive between a person and the page. The person plays the diver, the crab
//! commands whatever lives in the wreck. Everything that leaves here is JSON
//! without the order of the cards or what waits in the rooms ahead.
use super::{cards::*, weigh::Weighing, *};
use anyhow::{Result, ensure};
use serde::Deserialize;
use serde_json::{Map, Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub seed: u64,
    /// Every step so far, the crab's plans among them, to resume a saved run.
    #[serde(default)]
    pub moves: Vec<Action>,
}

/// Names and texts. The page asks once and refers to them by number.
pub fn library() -> Value {
    let lib = Library::standard();
    let marks = |m: Marks| -> Vec<_> {
        let all = [
            (Marks::SINKS, "sinks"),
            (Marks::DRIFTS, "drifts"),
            (Marks::READY, "ready"),
            (Marks::STAYS, "stays"),
            (Marks::DEEP, "deep"),
            (Marks::STUCK, "stuck"),
        ];
        let has = all.iter().filter(|(mark, _)| m.contains(*mark));
        has.map(|&(_, name)| name).collect()
    };
    let cards: Vec<_> = (lib.cards.iter())
        .map(|c| {
            let faces: Vec<_> = (c.faces.iter())
                .map(|f| {
                    json!({"cost": f.cost, "marks": marks(f.marks), "aimed": f.aimed(),
                        "text": text::face(lib, f, c.kind == Kind::Junk, None)})
                })
                .collect();
            json!({"id": c.id, "name": c.name, "kind": c.kind, "rarity": c.rarity, "art": c.art, "faces": faces})
        })
        .collect();
    let finds: Vec<_> = (lib.finds.iter())
        .map(|f| {
            json!({"id": f.id, "name": f.name, "rarity": f.rarity, "grand": f.grand, "art": f.art,
                "every": f.keeps.iter().map(|t| t.every).max().unwrap_or(0), "text": text::find(lib, f)})
        })
        .collect();
    let foes: Vec<_> = (lib.foes.iter())
        .map(|f| {
            let moves: Vec<_> = (f.moves.iter())
                .map(|m| json!({"name": m.name, "text": text::act(lib, m, None)}))
                .collect();
            json!({"id": f.id, "name": f.name, "art": f.art, "moves": moves})
        })
        .collect();
    let deals: Vec<_> = (lib.deals.iter())
        .map(|d| {
            let offers: Vec<_> = (d.offers.iter())
                .map(|o| json!({"say": o.say, "text": text::offer(lib, o)}))
                .collect();
            json!({"id": d.id, "name": d.name, "pitch": d.pitch, "offers": offers})
        })
        .collect();
    let statuses: Vec<_> = (ALL.iter())
        .map(|&s| json!({"id": s, "name": text::status(s), "harmful": s.harmful()}))
        .collect();
    json!({"cards": cards, "finds": finds, "foes": foes, "deals": deals, "statuses": statuses,
        "health": lib.health, "air": lib.air, "depths": DEPTHS, "rows": ROWS, "cols": COLS,
        "calm": fight::CALM, "deck": DECK})
}

fn item(item: Item) -> Value {
    json!({"def": item.def, "sharp": item.sharp})
}
fn body(b: &Body) -> Value {
    let status: Map<_, _> = (ALL.iter())
        .filter(|&&s| b.has(s) != 0)
        .map(|&s| {
            let name = serde_json::to_value(s).expect("a plain name");
            let name = name.as_str().unwrap_or_default().to_owned();
            (name, b.has(s).into())
        })
        .collect();
    json!({"health": b.health, "limit": b.limit, "guard": b.guard, "status": status})
}
/// A pile without its order.
fn pile(cards: &[Held]) -> Value {
    let mut all: Vec<_> = cards.iter().map(|h| (h.def, h.sharp)).collect();
    all.sort_unstable();
    let shown = all
        .into_iter()
        .map(|(def, sharp)| item(Item { def, sharp }));
    shown.collect()
}

/// A move in words the page can use, also when the table has long moved on.
fn describe(run: &Dive, action: Action) -> Value {
    let hand = |i: u8| {
        let h = run.fight.hand[usize::from(i)];
        json!({"def": h.def, "sharp": h.sharp})
    };
    let mut out = match (run.phase, action) {
        (_, Action::Go(col)) => {
            json!({"site": run.map[usize::from(run.row)][usize::from(col)], "col": col})
        }
        (Phase::Plan(i), Action::Plan(m)) => {
            json!({"foe": run.fight.foes[usize::from(i)].def, "plan": m})
        }
        (_, Action::Play { card, at }) => {
            let foe = run.fight.foes.get(usize::from(at));
            json!({"card": hand(card), "foe": foe.map(|f| f.def), "on": foe.map(|f| f.id)})
        }
        (Phase::Pick(what, _), Action::Pick(i)) => json!({"card": hand(i), "pick": what}),
        (Phase::Loot, Action::Take(i)) => json!({"card": item(run.loot[usize::from(i)])}),
        (_, Action::Take(i)) => json!({"find": run.grand[usize::from(i)]}),
        (_, Action::Rest) => json!({"heals": run.rest_heals()}),
        (phase, Action::Card(i)) => {
            let done = match phase {
                Phase::Trader | Phase::Deck(Term::Drop) => "drop",
                Phase::Deck(Term::Twin) => "twin",
                _ => "sharpen",
            };
            json!({"card": item(run.deck[usize::from(i)]), "done": done})
        }
        (_, Action::Buy(i)) => {
            let s = run.stock[usize::from(i)];
            match s.ware {
                Ware::Card(c) => json!({"card": item(c), "price": s.price}),
                Ware::Find(f) => json!({"find": f, "price": s.price}),
            }
        }
        (Phase::Deal(deal), Action::Choose(i)) => json!({"deal": deal, "offer": i}),
        _ => json!({}),
    };
    out["action"] = json!(action);
    // Copies of a card are the same move, and the ranking knows it by this.
    out["id"] = run.key(action).to_string().into();
    out
}

pub struct Descent {
    run: Dive,
    steps: Vec<(Dive, Action)>,
    seed: u64,
}

impl Descent {
    pub fn new(setup: Setup) -> Result<Self> {
        let mut own = Self {
            run: Dive::new(Library::standard(), setup.seed),
            steps: vec![],
            seed: setup.seed,
        };
        for action in setup.moves {
            ensure!(own.run.legal(action), "This run cannot be resumed");
            own.steps.push((own.run, action));
            own.run.apply(action, &mut ());
        }
        Ok(own)
    }
    /// For the dice of whoever thinks. Not the luck of the run itself, which
    /// would give away what comes.
    fn salt(&self) -> u64 {
        mix(self.seed ^ 0x6465_6570) ^ self.steps.len() as u64
    }

    /// The rooms you came through at this depth.
    fn path(&self) -> Vec<u8> {
        let here = self.steps.iter().filter(|(r, _)| r.depth == self.run.depth);
        here.filter_map(|(_, a)| match a {
            Action::Go(col) => Some(*col),
            _ => None,
        })
        .collect()
    }

    fn fight(&self) -> Value {
        let run = &self.run;
        let f = &run.fight;
        let foes: Vec<_> = (f.foes.iter())
            .map(|foe| {
                let mut out = body(&foe.body);
                out["id"] = foe.id.into();
                out["def"] = foe.def.into();
                if let Some(intent) = run.intent(foe) {
                    let m = &run.lib.foe(foe.def).moves[usize::from(foe.plan)];
                    let lens = text::Lens {
                        run,
                        foe: Some(foe),
                        grown: 0,
                    };
                    out["intent"] = json!(intent);
                    out["intent"]["name"] = m.name.clone().into();
                    out["intent"]["text"] = text::act(run.lib, m, Some(&lens)).into();
                }
                out
            })
            .collect();
        let hand: Vec<_> = (f.hand.iter())
            .map(|h| {
                let card = run.lib.card(h.def);
                let face = &card.faces[usize::from(h.sharp)];
                let lens = text::Lens {
                    run,
                    foe: None,
                    grown: h.grown.into(),
                };
                json!({"id": h.id, "def": h.def, "sharp": h.sharp, "free": h.free,
                    "cost": run.cost(h), "playable": run.phase == Phase::Turn && run.playable(h),
                    "text": text::face(run.lib, face, card.kind == Kind::Junk, Some(&lens)),
                    "now": run.tally(h)})
            })
            .collect();
        let keeps: Vec<_> = (f.keeps.iter())
            .map(|k| json!({"card": item(k.item), "n": k.n, "count": k.count}))
            .collect();
        json!({"rank": f.rank, "turn": f.turn, "air": f.air, "foes": foes, "hand": hand,
            "draw": pile(&f.draw), "discard": pile(&f.discard), "sunk": pile(&f.sunk), "keeps": keeps,
            "threat": run.threat(), "pressure": run.pressure(f.turn.saturating_add(1)), "played": f.played})
    }

    pub fn view(&self) -> Value {
        let run = &self.run;
        let mut open = vec![];
        run.actions(&mut open);
        let legal = |a: Action| open.contains(&a);
        let phase = match run.phase {
            Phase::Map => "map",
            Phase::Plan(_) => "plan",
            Phase::Turn => "turn",
            Phase::Pick(..) => "pick",
            Phase::Loot => "loot",
            Phase::Grand => "grand",
            Phase::Pocket => "pocket",
            Phase::Trader => "trader",
            Phase::Deal(_) => "deal",
            Phase::Deck(_) => "deck",
            Phase::Won => "won",
            Phase::Lost => "lost",
        };
        let finds: Vec<_> = (run.finds.iter().enumerate())
            .map(|(i, &def)| json!({"def": def, "count": run.fight.tallies[i].count}))
            .collect();
        let deck: Vec<_> = (run.deck.iter().enumerate())
            .map(|(i, &c)| {
                let mut out = item(c);
                out["open"] = legal(Action::Card(i as u8)).into();
                out
            })
            .collect();
        let mut out = json!({
            "phase": phase, "depth": run.depth, "row": run.row, "col": run.col, "rooms": run.rooms,
            "map": run.map, "ways": run.ways, "path": self.path(),
            "open": if run.phase == Phase::Map { run.open().collect() } else { vec![] },
            "you": body(&run.you), "pearls": run.pearls, "deck": deck, "finds": finds,
            "rescued": run.rescued, "steps": self.steps.len(),
        });
        if run.fighting() {
            out["fight"] = self.fight();
        }
        match run.phase {
            Phase::Pick(what, n) => {
                let hand = 0..run.fight.hand.len();
                let fits: Vec<_> = hand.filter(|&i| run.pickable(what, i)).collect();
                out["pick"] = json!({"what": what, "n": n, "fits": fits});
            }
            Phase::Loot => out["loot"] = run.loot.iter().map(|&c| item(c)).collect(),
            Phase::Grand => out["grand"] = json!(*run.grand),
            Phase::Pocket => {
                out["rest"] = json!({"n": run.rest_heals(), "legal": run.may_rest()});
            }
            Phase::Trader => {
                let stock: Vec<_> = (run.stock.iter().enumerate())
                    .map(|(i, s)| {
                        let mut out = json!({"price": s.price, "sold": s.sold,
                            "legal": legal(Action::Buy(i as u8))});
                        match s.ware {
                            Ware::Card(c) => out["card"] = item(c),
                            Ware::Find(f) => out["find"] = f.into(),
                        }
                        out
                    })
                    .collect();
                // Once it has taken a card, the trader has had enough.
                out["stock"] = stock.into();
                out["fee"] = run.fee.into();
            }
            Phase::Deal(deal) => {
                let offers = 0..run.lib.deals[usize::from(deal)].offers.len();
                let fair: Vec<_> = offers.map(|i| legal(Action::Choose(i as u8))).collect();
                out["deal"] = json!({"def": deal, "legal": fair});
            }
            Phase::Deck(term) => out["want"] = json!(term),
            _ => {}
        }
        out
    }

    /// What a card would certainly do, for the moment you hold it over someone.
    pub fn forecast(&self, card: u8, at: u8) -> Value {
        let run = &self.run;
        if run.phase != Phase::Turn || !run.legal(Action::Play { card, at }) {
            return Value::Null;
        }
        let then = run.forecast(card, at);
        let foes: Vec<_> = (run.fight.foes.iter())
            .map(|f| match then.spot(f.id) {
                Some(i) => {
                    let after = then.fight.foes[i].body;
                    json!({"id": f.id, "lost": f.body.health - after.health,
                        "guard": f.body.guard - after.guard})
                }
                None => json!({"id": f.id, "lost": f.body.health, "falls": true}),
            })
            .collect();
        json!({"foes": foes, "guard": then.you.guard - run.you.guard,
            "health": then.you.health - run.you.health, "threat": then.threat()})
    }

    pub fn act(&mut self, action: Action) -> Result<Value> {
        ensure!(self.run.legal(action), "That move is not available");
        let mut events = vec![];
        let shown = describe(&self.run, action);
        self.steps.push((self.run, action));
        self.run.apply(action, &mut events);
        Ok(json!({"move": shown, "events": events, "view": self.view()}))
    }

    /// The crab picks for every creature that has a choice. Without iterations
    /// they do as they like.
    pub fn plan(&mut self, iterations: usize) -> Value {
        let mut events = vec![];
        while let Phase::Plan(_) = self.run.phase {
            let action = brain::plan(&self.run, iterations, self.salt());
            self.steps.push((self.run, action));
            self.run.apply(action, &mut events);
        }
        json!({"events": events, "view": self.view()})
    }

    /// Every step so far, to save and resume.
    pub fn moves(&self) -> Value {
        self.steps.iter().map(|(_, a)| json!(a)).collect()
    }

    /// Your steps with what they were, for a list of moves.
    pub fn story(&self) -> Value {
        let own = |(_, (run, _)): &(usize, &(Dive, Action))| !matches!(run.phase, Phase::Plan(_));
        let steps = self.steps.iter().enumerate().filter(own);
        steps
            .map(|(step, (run, action))| {
                let mut out = describe(run, *action);
                out["step"] = step.into();
                out["depth"] = run.depth.into();
                out["rooms"] = run.rooms.into();
                out["turn"] = if run.fighting() { run.fight.turn } else { 0 }.into();
                out
            })
            .collect()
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
        ensure!(
            !run.over() && !matches!(run.phase, Phase::Plan(_)),
            "There is nothing to choose"
        );
        Ok(Comparison {
            weighing: Weighing::new(run, self.salt()),
            played,
        })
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
        let played = self.played.map(|a| run.key(a));
        let rows: Vec<_> = (self.weighing.verdicts().iter())
            .map(|v| {
                let mut out = describe(run, v.action);
                out["value"] = v.value.into();
                out["wins"] = v.wins.into();
                out["cost"] = v.cost.into();
                out["margin"] = v.margin.into();
                out["played"] = (played == Some(run.key(v.action))).into();
                out
            })
            .collect();
        json!({"fighting": run.fighting(), "deals": self.weighing.deals(), "moves": rows})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    /// Play a run by instinct at the table.
    fn played(seed: u64) -> Result<Descent> {
        let mut own = Descent::new(Setup {
            seed,
            moves: vec![],
        })?;
        let mut rng = StdRng::seed_from_u64(seed);
        while !own.run.over() {
            if let Phase::Plan(_) = own.run.phase {
                own.plan(0);
                continue;
            }
            let action = brain::instinct(&own.run, &mut vec![], &mut vec![], 3., &mut rng);
            if let Action::Play { card, at } = action {
                assert!(own.forecast(card, at)["foes"].is_array());
            }
            own.act(action)?;
        }
        Ok(own)
    }

    #[test]
    fn a_saved_run_resumes_exactly_and_its_moves_can_be_judged() -> Result<()> {
        let mut own = played(3)?;
        let moves = serde_json::from_value(own.moves())?;
        let again = Descent::new(Setup { seed: 3, moves })?;
        assert_eq!(own.view(), again.view());
        assert_eq!(own.story(), again.story());
        assert!(own.act(Action::Leave).is_err() && own.weigh(None).is_err());
        let story = own.story();
        let story = story.as_array().unwrap();
        for part in [0, story.len() / 3, story.len() / 2, story.len() - 1] {
            let step = story[part]["step"].as_u64().unwrap() as usize;
            let mut c = own.weigh(Some(step))?;
            c.run(5);
            c.run(5);
            let view = c.view();
            let moves = view["moves"].as_array().unwrap();
            assert_eq!(view["deals"], 10);
            let mine: Vec<_> = moves.iter().filter(|m| m["played"] == true).collect();
            assert_eq!(mine.len(), 1);
            assert_eq!(mine[0]["id"], story[part]["id"]);
            assert!(moves.iter().all(|m| m["cost"].as_f64() >= Some(0.)));
        }
        Ok(())
    }

    #[test]
    fn a_forecast_is_what_happens() -> Result<()> {
        let mut own = Descent::new(Setup {
            seed: 1,
            moves: vec![],
        })?;
        let go = own.view()["open"][0].as_u64().unwrap() as u8;
        own.act(Action::Go(go))?;
        own.plan(20);
        let view = own.view();
        let hand = view["fight"]["hand"].as_array().unwrap();
        let jab = hand.iter().position(|c| c["def"] == 0);
        let card = jab.expect("a jab in the first hand") as u8;
        let seen = own.forecast(card, 0);
        let before = view["fight"]["foes"][0]["health"].as_i64().unwrap();
        let after = own.act(Action::Play { card, at: 0 })?;
        let after = after["view"]["fight"]["foes"][0]["health"]
            .as_i64()
            .unwrap();
        assert_eq!(seen["foes"][0]["lost"], before - after);
        Ok(())
    }

    #[test]
    fn nothing_hidden_leaves_the_table() -> Result<()> {
        let mut own = Descent::new(Setup {
            seed: 8,
            moves: vec![],
        })?;
        let go = own.view()["open"][0].as_u64().unwrap() as u8;
        own.act(Action::Go(go))?;
        own.plan(0);
        let view = own.view();
        // Another order of the draw pile and other luck look the same.
        own.run.reseed(99);
        assert_eq!(own.view(), view);
        assert!(view.get("seed").is_none());
        Ok(())
    }
}
