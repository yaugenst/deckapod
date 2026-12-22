//! A match between a person and the computer. Everything that leaves here is
//! JSON filtered to what the person at seat 0 is allowed to know.
use super::{
    cards::{Library, Tribes},
    import::{self, Imported},
    moments::{Recap, Story, odds},
    rules::Event,
    *,
};
use crate::search::{Game, Line, Search, Settings};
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
        /// The page's own number for it. The view hands it back.
        #[serde(default)]
        index: Option<usize>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    /// One deck for you and one for the computer.
    pub decks: [Choice; 2],
    pub seed: u64,
    /// The `index` of every step so far, to resume a saved match.
    #[serde(default)]
    pub moves: Vec<i32>,
}

struct Step {
    before: Duel,
    /// None when the crab slipped itself a card.
    action: Option<Action>,
}
/// Stands for that in the saved moves, where other steps have their position
/// in the list of legal actions.
const SLIP: i32 = -1;

pub struct Match {
    g: Duel,
    decks: [Value; 2],
    seed: u64,
    steps: Vec<Step>,
    search: Option<Search<Duel>>,
    story: Story,
}

/// What the computer favors among moves that are about as good. This gives it a
/// temper or a style of play without making it blind.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Lean {
    /// How much of its chance to win it would give up, from 0 to 1.
    slack: f64,
    /// Going for your hero.
    face: f64,
    /// Fighting your units.
    trade: f64,
    /// Expensive cards.
    show: f64,
    /// Protecting itself.
    guard: f64,
    /// A unit it wants to see gone, by the view's id.
    grudge: Option<String>,
}
impl Lean {
    /// From 0 to 1.
    fn appeal(&self, g: &Duel, action: Action) -> f64 {
        let foe = Who::Hero(1 - g.side);
        let target = match action {
            Action::Attack(_, to) => Some(to),
            Action::Play(_, to, _) | Action::Power(to) => to,
            _ => None,
        };
        let mut sum = 0.;
        if target == Some(foe) {
            sum += self.face;
        }
        match action {
            Action::Attack(_, Who::Unit(_)) => sum += self.trade,
            Action::Play(i, ..) => {
                let card = &g.lib[g.player(g.side).hand[usize::from(i)].def];
                sum += self.show * f64::from(card.cost) / 10.;
                if card.keys.contains(Keys::GUARD) || target == Some(Who::Hero(g.side)) {
                    sum += self.guard;
                }
            }
            _ => {}
        }
        let grudge = self.grudge.as_deref();
        if grudge.is_some() && target.map(|t| json!(t)).as_ref().and_then(Value::as_str) == grudge {
            sum += 1.;
        }
        sum.clamp(0., 1.)
    }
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

/// The same for a card file, with how much of each card the duel can play. The
/// file has no hero powers or tokens. Those come from us, `ours` before the
/// file's own cards, and their texts use the words printed on the others.
pub fn real(file: &Imported) -> Value {
    let mut out = shelf(&file.library);
    let first = file.reports.values().map(|r| r.id.0).min().unwrap_or(0);
    for (i, card) in out["cards"].as_array_mut().unwrap().iter_mut().enumerate() {
        card["text"] = json!(reworded(card["text"].as_str().unwrap()));
        card["ours"] = json!(i < usize::from(first));
    }
    for (id, report) in &file.reports {
        let card = &mut out["cards"][usize::from(report.id.0)];
        card["id"] = json!(id);
        card["text"] = json!(file.library[report.id].text);
        card["cover"] = json!(report.cover);
        card["unread"] = json!(report.unread);
        card["number"] = json!(report.number);
        card["set"] = json!(report.set);
        card["classes"] = import::heroes(file.library[report.id].class).collect();
    }
    out["heroes"] = json!(file.heroes);
    out["powers"] = import::CLASSES
        .iter()
        .filter_map(|hero| Some(((*hero).to_owned(), json!(file.power(hero)?))))
        .collect();
    out
}

fn reworded(text: &str) -> String {
    let word = |w: &str| {
        match w {
            "unit" => "minion",
            "units" => "minions",
            "Guard" => "Taunt",
            "Shell" => "Divine Shield",
            "Venom" => "Poisonous",
            "Drain" => "Lifesteal",
            "Flurry" => "Windfury",
            "Regrow" => "Reborn",
            "Play" => "Battlecry",
            "Death" => "Deathrattle",
            same => same,
        }
        .to_owned()
    };
    let mut out = String::new();
    for piece in text.split_inclusive(|c: char| !c.is_alphabetic()) {
        let end = piece.trim_end_matches(|c: char| !c.is_alphabetic()).len();
        out += &word(&piece[..end]);
        out += &piece[end..];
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
pub(super) fn describe(g: &Duel, action: Action) -> Value {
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
                Choice::Own {
                    name,
                    hero,
                    cards,
                    index,
                } => {
                    let file = file.context("Load a card file first")?;
                    (*index, file.deck(name, hero, cards)?)
                }
            });
        }
        let first = (setup.seed & 1) as u8;
        let g = Duel::with(lib, [&decks[0].1, &decks[1].1], first, setup.seed);
        let mut game = Self {
            story: Story::new(&g),
            g,
            decks: [0, 1].map(|i: usize| {
                let (index, deck) = &decks[i];
                json!({"index": index, "name": deck.name, "hero": import::hero(deck.class)})
            }),
            seed: setup.seed,
            steps: vec![],
            search: None,
        };
        for index in setup.moves {
            if index == SLIP {
                game.cheat()?;
            } else {
                game.play(usize::try_from(index)?)?;
            }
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
        json!({"odds": odds(g), "turn": g.turn, "phase": phase, "side": g.side, "actor": g.actor(), "outcome": g.outcome,
            "you": side(YOU), "crab": side(CRAB), "actions": actions, "moves": self.steps.len()})
    }

    fn play(&mut self, index: usize) -> Result<Value> {
        let legal = self.legal();
        let action = *legal.get(index).context("That move is not available")?;
        let shown = describe(&self.g, action);
        let secret = concealed(&self.g, action);
        self.steps.push(Step {
            before: self.g,
            action: Some(action),
        });
        self.search = None;
        let mut events: Vec<Event> = vec![];
        self.g.apply(action, &mut events);
        let before = &self.steps[self.steps.len() - 1].before;
        let moments = self.story.watch(before, action, secret, &events, &self.g);
        let events: Vec<_> = events.into_iter().map(|e| public(self.g.lib, e)).collect();
        Ok(
            json!({"seat": self.steps.last().map(|s| s.before.side), "index": index,
            "action": if secret { Value::Null } else { shown }, "events": events, "moments": moments,
            "view": self.view()}),
        )
    }

    /// The crab helps itself to a card on its own turn. The page decides whether
    /// house rules allow that, and shows it, so that you can catch it.
    pub fn cheat(&mut self) -> Result<Value> {
        ensure!(
            self.g.actor() == Some(CRAB),
            "The crab only dares on its own turn"
        );
        let before = self.g;
        ensure!(self.g.slip(CRAB), "There is nothing to take");
        self.steps.push(Step {
            before,
            action: None,
        });
        self.search = None;
        Ok(
            json!({"seat": CRAB, "index": SLIP, "action": Value::Null, "events": [],
            "moments": [], "view": self.view()}),
        )
    }

    /// The card goes back where it was, as if nothing had happened. Too late
    /// once the crab has made its next move.
    pub fn caught(&mut self) -> Result<Value> {
        let slipped = self.steps.pop_if(|step| step.action.is_none());
        self.g = slipped.context("There is nothing to put back")?.before;
        self.search = None;
        Ok(self.view())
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

    /// Play the computer's favorite move from the thinking done so far, or one
    /// nearly as good that suits its mood better.
    pub fn respond(&mut self, lean: &Lean) -> Result<Value> {
        ensure!(self.g.actor() == Some(CRAB), "It is your move");
        if self.search.is_none() {
            self.think(1)?;
        }
        let search = self.search.as_ref().context("Think first")?;
        // A move that was barely tried has no value to go by.
        let mut lines = search.lines();
        let enough = lines[0].visits.div_ceil(20);
        lines.retain(|l| l.visits >= enough);
        let top = lines[0].value;
        let suits = |l: &Line<Action>| {
            let loss = (top - l.value).max(0.);
            if loss > lean.slack {
                return f64::MIN;
            }
            lean.slack * lean.appeal(&self.g, l.action) - loss
        };
        // The first of equals is the most trusted.
        let chosen = (0..lines.len()).rev().max_by(|&a, &b| {
            let (a, b) = (suits(&lines[a]), suits(&lines[b]));
            a.total_cmp(&b)
        });
        let chosen = lines.remove(chosen.context("The crab has no move")?);
        let rival = lines.iter().max_by(|a, b| a.value.total_cmp(&b.value));
        let thought = json!({"gap": rival.map(|l| chosen.value - l.value), "rival": rival.map(|l| self.gesture(l.action))});
        // What it expects knowing its own hand, so its mood can be a tell.
        let confidence = search.value();
        let index = self.legal().iter().position(|&a| a == chosen.action);
        let mut step = self.play(index.context("The crab has no move")?)?;
        step["confidence"] = json!(confidence);
        step["thought"] = thought;
        Ok(step)
    }

    /// Where a move would have started and gone, without naming any card.
    fn gesture(&self, action: Action) -> Value {
        match action {
            Action::Play(i, to, _) => json!({"hand": i, "to": to}),
            Action::Attack(from, to) => json!({"from": from, "to": to}),
            Action::Power(to) => json!({"power": true, "to": to}),
            Action::Keep(_) | Action::Pick(_) => json!({}),
            Action::End => json!({"end": true}),
        }
    }

    /// Look back at the turn you just ended, or at the last one of the match.
    pub fn recap(&self) -> Result<Recap> {
        let yours = |s: &&Step| s.before.side == YOU && s.before.phase != Phase::Opening;
        let turn = self
            .steps
            .iter()
            .rev()
            .find(yours)
            .context("You have not played yet")?;
        let turn = turn.before.turn;
        let steps: Vec<_> = self
            .steps
            .iter()
            .filter(yours)
            .filter(|s| s.before.turn == turn)
            .filter_map(|s| Some((s.before, s.action?)))
            .collect();
        let won = self.g.outcome == Outcome::Won(YOU);
        Ok(Recap::new(&steps, won, self.seed ^ u64::from(turn)))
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
            Some(s) => (s.before, s.action),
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
        let taken = step.action.context("No such decision")?;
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
        let same = crate::search::Game::key(&g, best) == crate::search::Game::key(&g, taken);
        let chosen = worth(taken);
        let best_worth = if same { chosen } else { worth(best) };
        Ok(json!({"turn": g.turn, "same": same,
            "played": {"action": describe(&g, taken), "value": chosen},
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
        let mut resumed = Match::new(setup(half.iter().map(|&i| i as i32).collect()))?;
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
                    game.respond(&Lean::default())?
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
            index: None,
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
                game.respond(&Lean::default())?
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

    #[test]
    fn a_stolen_card_goes_back_when_caught_and_stays_when_not() -> Result<()> {
        let setup = |moves| Setup {
            decks: [Choice::Listed(0), Choice::Listed(1)],
            seed: 6,
            moves,
        };
        let mut game = Match::new(setup(vec![]))?;
        let mut moves = vec![];
        assert!(game.caught().is_err());
        while game.g.actor() != Some(CRAB) || game.g.phase != Phase::Main {
            let index = game.legal().len() - 1;
            game.play(index)?;
            moves.push(index as i32);
        }
        let before = game.view();
        let held = |view: &Value| view["crab"]["hand"].as_array().unwrap().len();
        let step = game.cheat()?;
        assert_eq!(held(&step["view"]), held(&before) + 1);
        let hand = step["view"]["crab"]["hand"].as_array().unwrap();
        assert_eq!(hand.last(), Some(&Value::Null));
        assert_eq!(game.caught()?, before);
        game.cheat()?;
        moves.push(SLIP);
        game.think(20)?;
        let step = game.respond(&Lean::default())?;
        moves.push(step["index"].as_i64().unwrap() as i32);
        assert!(game.caught().is_err(), "Too late");
        assert_eq!(Match::new(setup(moves))?.view(), game.view());
        Ok(())
    }

    #[test]
    fn a_mood_bends_only_close_decisions() -> Result<()> {
        let play = |lean: &str| -> Result<(u32, u32)> {
            let lean: Lean = serde_json::from_str(lean)?;
            let (mut face, mut fights) = (0, 0);
            for seed in 0..3 {
                let decks = [Choice::Listed(2), Choice::Listed(0)];
                let mut game = Match::new(Setup {
                    decks,
                    seed,
                    moves: vec![],
                })?;
                while let Some(seat) = game.g.actor() {
                    game.think(120)?;
                    if seat == YOU {
                        let best = game.search.as_ref().and_then(Search::best);
                        let index = game.legal().iter().position(|&a| Some(a) == best);
                        game.act(index.unwrap())?;
                        continue;
                    }
                    let step = game.respond(&lean)?;
                    if step["action"]["type"] == "attack" {
                        let hero = step["action"]["to"]["card"].is_null();
                        *(if hero { &mut face } else { &mut fights }) += 1;
                    }
                    // What it nearly did is a place on the table, never a card.
                    let rival = step["thought"]["rival"].to_string();
                    assert!(!rival.contains("card"), "{rival}");
                }
            }
            Ok((face, fights))
        };
        let share = |(face, fights): (u32, u32)| f64::from(face) / f64::from(face + fights);
        let reckless = share(play(r#"{"slack": 0.1, "face": 1}"#)?);
        let brawler = share(play(r#"{"slack": 0.1, "trade": 1}"#)?);
        assert!(reckless > brawler + 0.1, "{reckless} {brawler}");
        assert!(play(r#"{"slak": 1}"#).is_err());
        Ok(())
    }

    /// Prints every moment of a few matches: cargo test moments_of -- --ignored --nocapture
    #[test]
    #[ignore = "for reading"]
    fn moments_of_some_matches() -> Result<()> {
        let mut count = std::collections::BTreeMap::<String, (u32, f64)>::new();
        let (mut turns, mut loud) = (0, 0);
        for seed in 0..12 {
            let mut game = Match::new(Setup {
                decks: [seed as usize % 4, (seed as usize / 4 + 1) % 4].map(Choice::Listed),
                seed,
                moves: vec![],
            })?;
            while let Some(seat) = game.g.actor() {
                let step = if seat == YOU {
                    // A decent player who errs now and then.
                    let lazy = game.steps.len() % 4 == 0 && game.g.phase == Phase::Main;
                    game.think(200)?;
                    let best = game.search.as_ref().and_then(Search::best);
                    let index = game.legal().iter().position(|&a| Some(a) == best);
                    let last = game.legal().len() - 1;
                    game.act(if lazy { last } else { index.unwrap() })?
                } else {
                    game.think(300)?;
                    game.respond(&Lean::default())?
                };
                let mut moments = step["moments"].as_array().unwrap().clone();
                if seat == YOU && step["action"]["type"] == "end" {
                    turns += 1;
                    let mut recap = game.recap()?;
                    recap.run(300);
                    recap.focus();
                    recap.run(500);
                    moments.extend(recap.moments(&describe));
                }
                loud += u32::from(moments.iter().any(|m| m["weight"].as_f64() >= Some(0.6)));
                for m in moments {
                    let entry = count.entry(m["kind"].as_str().unwrap().into()).or_default();
                    entry.0 += 1;
                    entry.1 += m["weight"].as_f64().unwrap();
                    if seed < 2 {
                        println!("{} t{} {m}", seed, step["view"]["turn"]);
                    }
                }
            }
        }
        for (kind, (n, sum)) in count {
            println!("{kind:12} {n:4} mean {:.2}", sum / f64::from(n));
        }
        println!("{turns} turns of yours, {loud} steps with a moment of 0.6 or more");
        Ok(())
    }
}
