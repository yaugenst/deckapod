//! A match between a person and the computer. Everything that leaves here is
//! JSON filtered to what the person at seat 0 is allowed to know.
use super::{
    cards::{Library, Tribes},
    import::{self, Imported},
    rules::Event,
    *,
};
use crate::search::{Game, Search, Settings};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

const YOU: u8 = 0;
const CRAB: u8 = 1;

#[derive(Clone, Deserialize)]
#[serde(untagged)]
pub enum Choice {
    /// A deck from the library's own list.
    Listed(usize),
    /// Any deck of real cards, by the ids in the card file.
    Own {
        name: String,
        hero: String,
        cards: Vec<String>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    /// One deck for you and one for the computer.
    pub decks: [Choice; 2],
    pub seed: u64,
    /// Positions in the list of legal actions, to resume a saved match.
    #[serde(default)]
    pub moves: Vec<usize>,
}

struct Step {
    before: Duel,
    action: Action,
}

pub struct Match {
    g: Duel,
    decks: [Value; 2],
    seed: u64,
    steps: Vec<Step>,
    search: Option<Search<Duel>>,
}

/// Every legal move at one of your decisions, each searched equally long on the
/// same hidden cards. It can continue in slices, like the search itself.
pub struct Ranking {
    step: usize,
    g: Duel,
    played: Option<Action>,
    moves: Vec<(Action, Search<Duel>)>,
}

/// Card text and deck lists. The page asks once and refers to cards by number.
pub fn library() -> Value {
    shelf(Library::standard())
}

/// The same for a card file, with how much of each card the duel can play.
pub fn real(file: &Imported) -> Value {
    let mut out = shelf(&file.library);
    for (id, report) in &file.reports {
        let card = &mut out["cards"][usize::from(report.id.0)];
        card["id"] = json!(id);
        card["cover"] = json!(report.cover);
        card["unread"] = json!(report.unread);
    }
    out
}

fn shelf(lib: &Library) -> Value {
    let cards: Vec<_> = lib
        .cards
        .iter()
        .map(|c| {
            json!({"name": c.name, "kind": c.kind, "cost": c.cost, "attack": c.attack, "health": c.health,
                "keys": keys(c.keys), "tribe": tribes(c.tribe), "crew": c.crew, "token": c.token,
                "text": c.text, "art": c.art})
        })
        .collect();
    let decks: Vec<_> = lib
        .decks
        .iter()
        .map(|d| {
            let mut list: Vec<(CardId, u8)> = vec![];
            for &id in &d.cards {
                match list.iter_mut().find(|(other, _)| *other == id) {
                    Some((_, n)) => *n += 1,
                    None => list.push((id, 1)),
                }
            }
            list.sort_by_key(|(id, _)| (lib[*id].cost, *id));
            json!({"id": d.key, "name": d.name, "hero": import::hero(d.class), "blurb": d.blurb,
                "power": d.power, "cards": list})
        })
        .collect();
    json!({"cards": cards, "decks": decks})
}

fn keys(keys: Keys) -> Vec<String> {
    let names = keys.iter_names();
    names.map(|(name, _)| name.to_ascii_lowercase()).collect()
}

fn tribes(t: Tribes) -> Option<String> {
    let names: Vec<_> = t
        .iter_names()
        .map(|(name, _)| name.to_ascii_lowercase())
        .collect();
    (!names.is_empty()).then(|| names.join(" and "))
}

/// Name an action by what it does on this position. Moves that come to the
/// same thing, such as playing either copy of a card, share an `id`.
fn describe(g: &Duel, action: Action) -> Value {
    let mut shown = detail(g, action);
    shown["id"] = json!(name(g, action));
    shown
}

fn name(g: &Duel, action: Action) -> String {
    format!("{:x}", g.key(action))
}

fn detail(g: &Duel, action: Action) -> Value {
    let me = g.player(g.side);
    let target = |who: Option<Who>| {
        who.map(|who| {
            let (seat, card) = match who {
                Who::Hero(seat) => (seat, None),
                Who::Unit(uid) => {
                    let (seat, slot) = g.find(uid).expect("a legal target is in play");
                    (seat, Some(g.player(seat).board[slot].def))
                }
            };
            json!({"id": who, "seat": seat, "card": card})
        })
    };
    match action {
        Action::Keep(mask) => json!({"type": "keep", "mask": mask}),
        Action::Play(i, to, at) => {
            let card = me.hand[usize::from(i)].def;
            json!({"type": "play", "hand": i, "card": card, "to": target(to), "at": at})
        }
        Action::Attack(from, to) => {
            json!({"type": "attack", "from": target(Some(from)), "to": target(Some(to))})
        }
        Action::Power(to) => json!({"type": "power", "card": me.power, "to": target(to)}),
        Action::Pick(i) => match &g.offer {
            Offer::Cards(cards, _) | Offer::Deck(cards) => {
                json!({"type": "pick", "index": i, "card": cards[usize::from(i)]})
            }
            Offer::Modes(modes, _) => {
                let mode = &modes[usize::from(i)];
                let text = super::text::option(g.lib, mode);
                json!({"type": "pick", "index": i, "mode": mode.name, "text": text})
            }
            Offer::Aims(aims, ..) => {
                json!({"type": "pick", "index": i, "to": target(Some(aims[usize::from(i)]))})
            }
            Offer::None => json!({"type": "pick", "index": i}),
        },
        Action::End => json!({"type": "end"}),
    }
}

/// Secrets stay face down until they show themselves.
fn concealed(g: &Duel, action: Action) -> bool {
    match action {
        _ if g.side != CRAB => false,
        Action::Pick(_) | Action::Keep(_) => true,
        Action::Play(i, ..) => {
            let card = g.player(CRAB).hand[usize::from(i)].def;
            g.lib[card].trap.is_some()
        }
        _ => false,
    }
}

fn public(lib: &Library, event: Event) -> Event {
    match event {
        Event::Play {
            seat: CRAB,
            card: Some(card),
            target,
        } if lib[card].trap.is_some() => Event::Play {
            seat: CRAB,
            card: None,
            target,
        },
        Event::Draw { seat: CRAB, .. } => Event::Draw {
            seat: CRAB,
            card: None,
        },
        Event::Gain {
            seat: CRAB,
            secret: true,
            ..
        } => Event::Gain {
            seat: CRAB,
            card: None,
            secret: true,
        },
        event => event,
    }
}

impl Match {
    pub fn new(setup: Setup) -> Result<Self> {
        Self::start(Library::standard(), None, setup)
    }

    /// A match with real cards.
    pub fn with(file: &'static Imported, setup: Setup) -> Result<Self> {
        Self::start(&file.library, Some(file), setup)
    }

    fn start(lib: &'static Library, file: Option<&Imported>, setup: Setup) -> Result<Self> {
        let mut decks = vec![];
        for choice in &setup.decks {
            decks.push(match choice {
                Choice::Listed(i) => {
                    let deck = lib.decks.get(*i).context("Choose a deck from the list")?;
                    (Some(*i), deck.clone())
                }
                Choice::Own { name, hero, cards } => {
                    let file = file.context("Load a card file first")?;
                    (None, file.deck(name, hero, cards)?)
                }
            });
        }
        let first = (setup.seed & 1) as u8;
        let mut game = Self {
            g: Duel::with(lib, [&decks[0].1, &decks[1].1], first, setup.seed),
            decks: [0, 1].map(|i: usize| {
                let (index, deck) = &decks[i];
                json!({"index": index, "name": deck.name, "hero": import::hero(deck.class)})
            }),
            seed: setup.seed,
            steps: vec![],
            search: None,
        };
        for index in setup.moves {
            game.play(index)?;
        }
        Ok(game)
    }

    fn legal(&self) -> Vec<Action> {
        let mut out = vec![];
        self.g.actions(&mut out);
        out
    }

    pub fn view(&self) -> Value {
        let g = &self.g;
        let side = |seat: u8| {
            let p = g.player(seat);
            let board: Vec<_> = p
                .board
                .iter()
                .enumerate()
                .map(|(slot, u)| {
                    json!({"id": Who::Unit(u.uid), "card": u.def, "attack": g.power(seat, slot),
                        "health": u.health, "max": u.max, "keys": keys(u.abilities()), "frozen": u.frozen,
                        "silent": u.silent, "asleep": u.fresh && !u.has(Keys::RUSH | Keys::CHARGE),
                        "charms": u.charms.iter().map(|&id| &g.lib[id].name).collect::<Vec<_>>()})
                })
                .collect();
            let hand: Vec<_> = p
                .hand
                .iter()
                .map(|c| {
                    let seen = seat == YOU || c.origin == Origin::Known;
                    seen.then(|| json!({"card": c.def, "cost": g.price(seat, c)}))
                })
                .collect();
            let secrets: Vec<_> = p
                .secrets
                .iter()
                .map(|c| (seat == YOU).then_some(c.def))
                .collect();
            let weapon = p.armed().then(|| {
                json!({"card": p.weapon.def, "attack": p.weapon.attack + p.edge,
                    "durability": p.weapon.durability})
            });
            json!({"attack": g.swing(seat), "weapon": weapon, "frozen": p.frozen, "immune": p.immune,
                "secrets": secrets, "locked": p.locked, "owed": p.owed, "deck": self.decks[usize::from(seat)]["index"],
                "name": self.decks[usize::from(seat)]["name"], "hero": self.decks[usize::from(seat)]["hero"], "health": p.health, "armor": p.armor, "mana": p.mana,
                "crystals": p.crystals, "power": p.power, "powered": p.powered, "left": p.deck.len(),
                "fatigue": p.fatigue, "board": board, "hand": hand})
        };
        // The computer's options would reveal its hand.
        let yours = g.actor() == Some(YOU);
        let actions: Vec<_> = if yours {
            self.legal().iter().map(|&a| describe(g, a)).collect()
        } else {
            vec![]
        };
        let phase = match g.phase {
            Phase::Opening => "opening",
            Phase::Main => "main",
            Phase::Choice => "choice",
            Phase::Over => "over",
        };
        json!({"odds": self.odds(), "turn": g.turn, "phase": phase, "side": g.side, "actor": g.actor(), "outcome": g.outcome,
            "you": side(YOU), "crab": side(CRAB), "actions": actions, "moves": self.steps.len()})
    }

    /// Your chance to win at a glance, from what both players can see. Good for
    /// noticing a swing. `rank` judges much better, but takes its time.
    fn odds(&self) -> f32 {
        let mut scores = vec![];
        self.g.scores(&mut scores);
        scores[usize::from(YOU)]
    }

    fn play(&mut self, index: usize) -> Result<Value> {
        let legal = self.legal();
        let action = *legal.get(index).context("That move is not available")?;
        let shown = describe(&self.g, action);
        let secret = concealed(&self.g, action);
        self.steps.push(Step {
            before: self.g,
            action,
        });
        self.search = None;
        let mut events: Vec<Event> = vec![];
        self.g.apply(action, &mut events);
        let events: Vec<_> = events.into_iter().map(|e| public(self.g.lib, e)).collect();
        Ok(
            json!({"seat": self.steps.last().map(|s| s.before.side), "index": index,
            "action": if secret { Value::Null } else { shown }, "events": events, "view": self.view()}),
        )
    }

    /// Your move, by its position in the view's list of actions.
    pub fn act(&mut self, index: usize) -> Result<Value> {
        ensure!(self.g.actor() == Some(YOU), "Wait for the crab");
        self.play(index)
    }

    /// Consider the current position for a while, whoever is to move. Repeated
    /// calls continue the same search. Returns the iterations spent so far.
    pub fn think(&mut self, iterations: usize) -> Result<u32> {
        let seat = self.g.actor().context("The match is over")?;
        let seed = self.seed.wrapping_add(self.steps.len() as u64 * 7919);
        let search = self.search.get_or_insert_with(|| {
            Search::new(self.g, usize::from(seat), seed, Settings::default())
        });
        search.run(iterations);
        Ok(search.iterations())
    }

    /// Play the computer's favorite move from the thinking done so far.
    pub fn respond(&mut self) -> Result<Value> {
        ensure!(self.g.actor() == Some(CRAB), "It is your move");
        if self.search.is_none() {
            self.think(1)?;
        }
        let best = self.search.as_ref().and_then(Search::best);
        let index = self.legal().iter().position(|&a| Some(a) == best);
        // What it expects knowing its own hand, so its mood can be a tell.
        let confidence = self.search.as_ref().map(Search::value);
        let mut step = self.play(index.context("The crab has no move")?)?;
        step["confidence"] = json!(confidence);
        Ok(step)
    }

    /// The moves the computer would consider in your place, best first.
    pub fn hint(&self) -> Result<Value> {
        ensure!(self.g.actor() == Some(YOU), "Wait for the crab");
        let search = self.search.as_ref().context("Think first")?;
        let legal = self.legal();
        let lines: Vec<_> = search
            .lines()
            .iter()
            .take(3)
            .filter(|l| l.visits > 0)
            .map(|l| {
                json!({"index": legal.iter().position(|a| *a == l.action),
                    "action": describe(&self.g, l.action), "value": l.value, "visits": l.visits})
            })
            .collect();
        Ok(json!(lines))
    }

    /// Let the computer play both seats to the end, thinking equally long about
    /// every move. Returns the moves as positions in the list of legal actions.
    pub fn finish(&mut self, iterations: usize) -> Result<Vec<usize>> {
        let mut moves = vec![];
        while self.g.actor().is_some() {
            self.think(iterations)?;
            let best = self.search.as_ref().and_then(Search::best);
            let index = self.legal().iter().position(|&a| Some(a) == best);
            let index = index.context("No move to play")?;
            self.play(index)?;
            moves.push(index);
        }
        Ok(moves)
    }

    /// Your decisions that offered a real choice, for a review afterwards.
    pub fn decisions(&self) -> Vec<usize> {
        let mut out = vec![];
        for (i, step) in self.steps.iter().enumerate() {
            if step.before.side == YOU && step.before.phase != Phase::Opening {
                let mut legal = vec![];
                step.before.actions(&mut legal);
                if legal.len() > 1 {
                    out.push(i);
                }
            }
        }
        out
    }

    /// Rank the moves at an earlier step of yours, or at the decision you face
    /// now. It judges from your seat, without the cards you cannot see.
    pub fn rank(&self, step: Option<usize>) -> Result<Ranking> {
        let step = step.unwrap_or(self.steps.len());
        let (g, played) = match self.steps.get(step) {
            Some(s) => (s.before, Some(s.action)),
            None if step == self.steps.len() => (self.g, None),
            None => bail!("No such decision"),
        };
        ensure!(g.actor() == Some(YOU), "That is not your decision");
        let mut legal = vec![];
        g.actions(&mut legal);
        let mut seen = vec![];
        // Two copies of a card are one move.
        legal.retain(|&a| {
            let key = g.key(a);
            let fresh = !seen.contains(&key);
            seen.push(key);
            fresh
        });
        let seed = self.seed.wrapping_add(step as u64 * 7919);
        let search = |a| Search::committed(g, usize::from(YOU), seed, Settings::default(), a);
        let moves = legal.into_iter().map(|a| (a, search(a))).collect();
        Ok(Ranking {
            step,
            g,
            played,
            moves,
        })
    }

    /// Compare the move you made with the one the computer prefers. It judges
    /// from your seat, without knowing the hidden cards you could not see.
    pub fn review(&self, step: usize, iterations: usize) -> Result<Value> {
        let step = self.steps.get(step).context("No such decision")?;
        ensure!(step.before.side == YOU, "That was the crab's move");
        let g = step.before;
        let seat = usize::from(YOU);
        let settings = Settings::default();
        let mut search = Search::new(g, seat, self.seed, settings);
        search.run(iterations);
        let best = search.best().context("No move to review")?;
        // The same seed deals both lines the same hidden cards.
        let worth = |action| {
            let mut search = Search::committed(g, seat, self.seed ^ 1, settings, action);
            search.run(iterations);
            search.value()
        };
        let same = crate::search::Game::key(&g, best) == crate::search::Game::key(&g, step.action);
        let chosen = worth(step.action);
        let best_worth = if same { chosen } else { worth(best) };
        Ok(json!({"turn": g.turn, "same": same,
            "played": {"action": describe(&g, step.action), "value": chosen},
            "best": {"action": describe(&g, best), "value": best_worth}}))
    }
}

impl Ranking {
    pub fn run(&mut self, iterations: usize) {
        for (_, search) in &mut self.moves {
            search.run(iterations);
        }
    }

    /// Best first. Values are estimates that more iterations can still move, by
    /// more than their sampling noise suggests, so no margin is claimed.
    pub fn view(&self) -> Value {
        let mut rows: Vec<_> = self.moves.iter().collect();
        rows.sort_by(|(_, a), (_, b)| b.value().total_cmp(&a.value()));
        let moves: Vec<_> = rows
            .iter()
            .map(|(action, search)| {
                json!({"id": name(&self.g, *action), "action": describe(&self.g, *action),
                    "value": search.value(), "visits": search.iterations()})
            })
            .collect();
        json!({"step": self.step, "turn": self.g.turn, "played": self.played.map(|a| name(&self.g, a)), "moves": moves})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_match_resumes_exactly() -> Result<()> {
        let setup = |moves| Setup {
            decks: [Choice::Listed(3), Choice::Listed(1)],
            seed: 77,
            moves,
        };
        let mut game = Match::new(setup(vec![]))?;
        let moves = game.finish(40)?;
        assert_eq!(game.view()["phase"], "over");
        let won = game.view()["outcome"]["won"] == json!(YOU);
        assert_eq!(game.view()["odds"], json!(f32::from(u8::from(won))));
        let (half, rest) = moves.split_at(moves.len() / 2);
        let mut resumed = Match::new(setup(half.to_vec()))?;
        assert_eq!(resumed.finish(40)?, rest);
        assert_eq!(resumed.view(), game.view());
        assert!(Match::new(setup(vec![999])).is_err());
        let decision = game.decisions()[3];
        let review = game.review(decision, 100)?;
        assert!(review["best"]["value"].as_f64().unwrap() > 0.);
        Ok(())
    }

    #[test]
    fn a_ranking_gives_every_move_the_same_chance() -> Result<()> {
        let mut game = Match::new(Setup {
            decks: [Choice::Listed(1), Choice::Listed(2)],
            seed: 8,
            moves: vec![],
        })?;
        game.finish(20)?;
        for step in game.decisions() {
            let mut ranking = game.rank(Some(step))?;
            ranking.run(10);
            ranking.run(10);
            let view = ranking.view();
            let moves = view["moves"].as_array().unwrap();
            let g = &game.steps[step].before;
            let mut legal = vec![];
            g.actions(&mut legal);
            let mut keys: Vec<_> = legal.iter().map(|&a| format!("{:x}", g.key(a))).collect();
            keys.sort_unstable();
            keys.dedup();
            let mut ids: Vec<_> = moves.iter().map(|m| m["id"].as_str().unwrap()).collect();
            assert!(ids.contains(&view["played"].as_str().unwrap()));
            ids.sort_unstable();
            assert_eq!(ids, keys);
            assert!(moves.iter().all(|m| m["visits"] == 20));
            assert!(moves.is_sorted_by_key(|m| -m["value"].as_f64().unwrap()));
        }
        let crab = (0..game.steps.len()).find(|&i| game.steps[i].before.side == CRAB);
        assert!(game.rank(crab).is_err(), "The crab's choices are secret");
        assert!(game.rank(None).is_err(), "The match is over");
        Ok(())
    }

    #[test]
    fn a_decision_ranks_alike_before_and_after_it_is_made() -> Result<()> {
        let mut game = Match::new(Setup {
            decks: [Choice::Listed(0), Choice::Listed(3)],
            seed: 5,
            moves: vec![],
        })?;
        while game.g.actor() != Some(YOU) || game.g.phase == Phase::Opening {
            game.play(0)?;
        }
        let rank = |game: &Match, step| -> Result<Value> {
            let mut ranking = game.rank(step)?;
            ranking.run(30);
            Ok(ranking.view())
        };
        let mut before = rank(&game, None)?;
        assert!(before["played"].is_null());
        let ids = |moves: &Value| -> std::collections::BTreeSet<String> {
            let moves = moves.as_array().unwrap().iter();
            moves.map(|m| m["id"].to_string()).collect()
        };
        assert_eq!(ids(&game.view()["actions"]), ids(&before["moves"]));
        let step = before["step"].as_u64().unwrap() as usize;
        game.play(0)?;
        let after = rank(&game, Some(step))?;
        before["played"] = after["played"].clone();
        assert_eq!(before, after);
        Ok(())
    }

    #[test]
    fn nothing_about_the_other_hand_reaches_the_page() -> Result<()> {
        for seed in 0..12 {
            let mut game = Match::new(Setup {
                decks: [Choice::Listed(0), Choice::Listed(1)],
                seed,
                moves: vec![],
            })?;
            while let Some(seat) = game.g.actor() {
                game.think(4)?;
                let step = if seat == YOU {
                    game.act(0)?
                } else {
                    assert_eq!(game.view()["actions"], json!([]));
                    game.respond()?
                };
                for event in step["events"].as_array().unwrap() {
                    if event["seat"] == CRAB && event["event"] == "draw" {
                        assert_eq!(event["card"], Value::Null);
                    }
                }
                let hand = step["view"]["crab"]["hand"].as_array().unwrap();
                for (shown, card) in hand.iter().zip(game.g.players[1].hand.iter()) {
                    assert_eq!(shown.is_null(), card.origin != Origin::Known);
                }
            }
        }
        Ok(())
    }

    /// Weapons, secrets and custom decks, from a file to the end of a match.
    #[test]
    fn real_cards_play_a_whole_match_without_showing_secrets() -> Result<()> {
        let file = import::import(include_str!("../../cards/test-file.json"))?;
        let file: &'static Imported = Box::leak(Box::new(file));
        let deck = |ids: [&str; 5]| Choice::Own {
            name: "Mine".into(),
            hero: "HUNTER".into(),
            cards: ids.repeat(5).into_iter().map(String::from).collect(),
        };
        let setup = Setup {
            decks: [
                deck(["S2", "S3", "S4", "S7", "S10"]),
                deck(["S1", "S6", "S6", "S6", "S8"]),
            ],
            seed: 4,
            moves: vec![],
        };
        let mut game = Match::with(file, setup)?;
        assert_eq!(game.view()["you"]["hero"], "HUNTER");
        let trap = json!(file.reports["S6"].id);
        let mut hidden = 0;
        while let Some(seat) = game.g.actor() {
            let step = if seat == YOU {
                game.think(30)?;
                let best = game.search.as_ref().and_then(Search::best);
                let index = game.legal().iter().position(|&a| Some(a) == best);
                game.act(index.unwrap())?
            } else {
                game.think(30)?;
                game.respond()?
            };
            for secret in step["view"]["crab"]["secrets"].as_array().unwrap() {
                assert_eq!(*secret, Value::Null);
                hidden += 1;
            }
            for event in step["events"].as_array().unwrap() {
                assert!(event["event"] != "play" || event["card"] != trap);
            }
            if seat == CRAB {
                assert_ne!(step["action"]["card"], trap);
            }
        }
        assert!(hidden > 0, "No secret was ever laid");
        Ok(())
    }
}
