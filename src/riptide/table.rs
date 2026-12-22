//! A match between a person and the computer. Everything that leaves here is
//! JSON filtered to what the person at seat 0 is allowed to know.
use super::{
    brain::{features, judge},
    cards::{Act, Effect, To},
    text::describe,
    *,
};
use crate::search::{Game, Search, Settings};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

const YOU: u8 = 0;
const CRAB: u8 = 1;
/// More ways to attack or block than this are not compared.
const PLANS: usize = 24;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    /// One deck for you and one for the computer.
    pub decks: [usize; 2],
    pub seed: u64,
    /// Your steps and the crab's so far, to resume a saved match.
    #[serde(default)]
    pub moves: Vec<Vec<usize>>,
}

/// One move as a player sees it. Naming all attackers or all blockers is one.
struct Move {
    before: Riptide,
    plan: Vec<Action>,
}

pub struct Match {
    g: Riptide,
    decks: [usize; 2],
    seed: u64,
    steps: Vec<Move>,
    search: Option<Search<Riptide>>,
}

/// The moves at one of your decisions, each searched equally long on the same
/// hidden cards. It can continue in slices, like the search itself.
pub struct Ranking {
    step: usize,
    g: Riptide,
    played: Option<String>,
    moves: Vec<(Vec<Action>, Search<Riptide>)>,
}

/// Cards and deck lists. The page asks once and refers to cards by number.
pub fn library() -> Value {
    let lib = Library::standard();
    let colors = |mask: u8| -> String {
        let letters = cards::LETTERS.iter().enumerate();
        letters
            .filter(|(i, _)| mask & 1 << i != 0)
            .map(|(_, c)| c)
            .collect()
    };
    let cards: Vec<_> = (lib.cards.iter())
        .map(|c| {
            json!({"id": c.id, "name": c.name, "kind": c.kind, "price": c.cost.to_string(),
                "cost": c.cost.total(), "attack": c.body[0], "health": c.body[1], "keys": keys(c.keys),
                "colors": colors(c.color_mask()), "gives": c.gives, "token": c.token, "quick": c.quick(),
                "aura": c.is_aura(), "text": describe(lib, c), "art": c.art})
        })
        .collect();
    let decks: Vec<_> = (lib.decks.iter())
        .map(|d| {
            let mut list: Vec<(CardId, u8)> = vec![];
            for &id in &d.cards {
                match list.iter_mut().find(|(other, _)| *other == id) {
                    Some((_, n)) => *n += 1,
                    None => list.push((id, 1)),
                }
            }
            list.sort_by_key(|(id, _)| {
                let card = lib.card(*id);
                (card.kind == Kind::Land, card.cost.total(), *id)
            });
            let mask = d.cards.iter().fold(0, |m, &id| m | lib.card(id).color_mask());
            json!({"id": d.id, "name": d.name, "blurb": d.blurb, "colors": colors(mask), "cards": list})
        })
        .collect();
    json!({"cards": cards, "decks": decks})
}

fn keys(keys: Keys) -> Vec<String> {
    let names = keys.iter_names();
    names.map(|(name, _)| name.to_ascii_lowercase()).collect()
}

/// Your chance to win, from what both players can see.
fn odds(g: &Riptide) -> f32 {
    match g.outcome {
        Outcome::Open => {
            let mut seen = features(g);
            for hidden in brain::HIDDEN {
                seen[hidden] = 0.;
            }
            judge(&seen, &g.lib.weights)
        }
        Outcome::Draw => 0.5,
        Outcome::Won(seat) => f32::from(u8::from(seat == YOU)),
    }
}

fn legal(g: &Riptide) -> Vec<Action> {
    let mut out = vec![];
    g.actions(&mut out);
    out
}
/// Attackers or blockers are being named.
fn naming(g: &Riptide) -> bool {
    !g.asking && g.choice == Choice::None && matches!(g.step, Step::Attack | Step::Block)
}

fn shown(g: &Riptide, who: Who) -> Value {
    let (seat, card) = match who {
        Who::Player(seat) => (seat, None),
        Who::Card(uid) => {
            let (seat, p) = g.find(uid).expect("a legal target is on the table");
            (seat as u8, Some(p.def))
        }
        Who::Item(uid) => {
            let item = g.stack.iter().find(|i| i.uid == uid);
            let item = item.expect("a legal target is on the stack");
            (item.seat, Some(item.def))
        }
        Who::Buried(def) => (g.actor().unwrap_or_default(), Some(def)),
    };
    json!({"id": who, "seat": seat, "card": card})
}

/// Name a move by what it does on this position.
fn detail(g: &Riptide, plan: &[Action]) -> Value {
    let me = &g.players[usize::from(g.actor().unwrap_or_default())];
    let aims = |aims: Aims| -> Vec<Value> { aims.iter().flatten().map(|&w| shown(g, w)).collect() };
    if naming(g) {
        let units = plan.iter().filter_map(|a| match *a {
            Action::Attack(uid) => Some(shown(g, Who::Card(uid))),
            Action::Block(uid, attacker) => Some(json!([
                shown(g, Who::Card(uid)),
                shown(g, Who::Card(attacker))
            ])),
            _ => None,
        });
        let kind = if g.step == Step::Attack {
            "attack"
        } else {
            "block"
        };
        return json!({"type": kind, "units": units.collect::<Vec<_>>()});
    }
    match plan[0] {
        Action::Keep => json!({"type": "keep"}),
        Action::Again => json!({"type": "again"}),
        Action::Land(i) => json!({"type": "land", "hand": i, "card": me.hand[usize::from(i)].def}),
        Action::Cast(i, to) => {
            json!({"type": "cast", "hand": i, "card": me.hand[usize::from(i)].def, "aims": aims(to)})
        }
        Action::Use(uid, to) => {
            json!({"type": "use", "from": shown(g, Who::Card(uid)), "aims": aims(to)})
        }
        Action::Pick(i) => match g.choice {
            Choice::Discard(_) => {
                json!({"type": "discard", "hand": i, "card": me.hand[usize::from(i)].def})
            }
            Choice::Scry { kept, .. } => {
                let card = me.deck[me.deck.len() - 1 - usize::from(kept)];
                json!({"type": "scry", "card": card, "sink": i == 1})
            }
            Choice::Sacrifice => {
                let uid = me.field[usize::from(i)].uid;
                json!({"type": "sacrifice", "from": shown(g, Who::Card(uid))})
            }
            Choice::Aim(item) => {
                let mut options = List::default();
                g.options(&g.aims(&item)[0], item.seat.into(), item.this, &mut options);
                json!({"type": "aim", "card": item.def, "aims": [shown(g, options[usize::from(i)])]})
            }
            Choice::None => Value::Null,
        },
        Action::Attack(_) | Action::Block(..) => Value::Null,
        Action::Pass => {
            // What passing means depends on what it lets happen.
            let item = g.stack.last().filter(|_| g.asking);
            let me = &g.players[usize::from(g.side)];
            let attack = g.step == Step::Main && me.field.iter().any(Perm::may_attack);
            json!({"type": "pass", "step": g.step, "asked": g.asking, "card": item.map(|i| i.def),
                "attack": attack && !g.asking})
        }
    }
}

/// Moves that come to the same thing share a name: either copy of a card, or
/// either of two like creatures attacking.
fn name(g: &Riptide, plan: &[Action]) -> String {
    if !naming(g) {
        return format!("{:x}", g.key(plan[0]));
    }
    let look = |uid: u16| {
        let (_, p) = g.find(uid).expect("on the table");
        let state = [p.power(), p.toughness(), p.damage].map(|n| n as u64 & 0xff);
        let keys = u64::from(p.abilities().bits());
        state
            .iter()
            .fold(u64::from(p.def.0) << 16 | keys, |h, n| h << 8 | n)
    };
    let mut parts: Vec<_> = (plan.iter())
        .filter_map(|a| match *a {
            Action::Attack(uid) => Some((look(uid), 0)),
            Action::Block(uid, attacker) => Some((look(uid), look(attacker))),
            _ => None,
        })
        .collect();
    parts.sort_unstable();
    let mix = |h: u64, n: u64| (h ^ n).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23);
    let start = 1 + g.step as u64;
    let id = parts.iter().fold(start, |h, &(a, b)| mix(mix(h, a), b));
    format!("{id:x}")
}
fn label(g: &Riptide, plan: &[Action]) -> Value {
    let mut out = detail(g, plan);
    out["id"] = json!(name(g, plan));
    out
}

/// Every way to name attackers or blockers from here on.
fn plans(g: &Riptide) -> Vec<(Vec<Action>, f32)> {
    fn go(g: &Riptide, plan: &mut Vec<Action>, sum: f32, out: &mut Vec<(Vec<Action>, f32)>) {
        if out.len() >= 4096 {
            return;
        }
        let (step, legal) = (g.step, legal(g));
        let mut odds = vec![];
        g.instinct(&legal, &mut odds);
        for (&action, tempting) in legal.iter().zip(odds) {
            let mut next = *g;
            next.apply(action, &mut ());
            plan.push(action);
            if naming(&next) && next.step == step && action != Action::Pass {
                go(&next, plan, sum + tempting, out);
            } else {
                out.push((plan.clone(), sum + tempting));
            }
            plan.pop();
        }
    }
    let mut out = vec![];
    go(g, &mut vec![], 0., &mut out);
    out
}

/// Whether a chance to answer is worth a question. The rules offer one after
/// every little thing. Answering your own spells, or anything that does not
/// concern you with something that could wait, is left out.
fn matters(g: &Riptide) -> bool {
    let me = usize::from(YOU);
    let tactical = |effects: &[Effect]| {
        effects.iter().any(|e| {
            !matches!(
                e.act,
                Act::Draw { .. } | Act::Scry { .. } | Act::Gain { .. } | Act::Settle | Act::Salvage
            )
        })
    };
    let fighting = |uid: u16| {
        let found = g.find(uid);
        found.is_some_and(|(_, p)| p.attacking || p.blocks != 0)
    };
    let own = |who: Option<Who>| match who {
        Some(Who::Player(seat)) => seat == YOU,
        Some(Who::Card(uid)) => g.find(uid).is_some_and(|(seat, _)| seat == me),
        Some(Who::Item(uid)) => g.stack.iter().any(|i| i.uid == uid && i.seat == YOU),
        _ => false,
    };
    // What the top of the stack could do to you.
    let concerned = g.stack.last().map(|item| {
        let wide = g.effects(item).iter().any(|e| match e.act {
            Act::Damage { .. } => matches!(e.to, To::All(_)),
            Act::Sacrifice => e.to == To::Opponent,
            _ => false,
        });
        let hit = item.aims.iter().any(|&a| own(a)) || wide;
        (item.seat == CRAB, hit)
    });
    let yours = g.side == YOU;
    legal(g).iter().any(|action| {
        let (effects, creature, itself) = match *action {
            Action::Cast(i, _) => {
                let card = g.card(g.players[me].hand[usize::from(i)].def);
                (&card.effects, card.kind == Kind::Creature, None)
            }
            Action::Use(uid, _) => {
                let (_, p) = g.find(uid).expect("on the table");
                let (_, ability) = g.usable(me, p).expect("a legal ability");
                let alone = ability.effects.iter().all(|e| e.to == To::This);
                (&ability.effects, false, alone.then_some(uid))
            }
            _ => return false,
        };
        let counters = effects.iter().any(|e| matches!(e.act, Act::Counter { .. }));
        match concerned {
            Some((false, _)) => return false,
            Some((true, hit)) => {
                let helps = itself.is_none_or(|uid| {
                    let item = g.stack.last().expect("just looked at");
                    item.aims.contains(&Some(Who::Card(uid)))
                });
                return counters || hit && helps && (creature || tactical(effects));
            }
            None => {}
        }
        let tokens = effects.iter().all(|e| matches!(e.act, Act::Token { .. }));
        match g.step {
            _ if counters => false,
            // Before blocks only the defender gains by an answer.
            Step::Charge => !yours && itself.is_none() && (creature || tactical(effects)),
            Step::Clash => !creature && tactical(effects) && !tokens && itself.is_none_or(fighting),
            Step::End => !yours && itself.is_none(),
            _ => false,
        }
    })
}

/// What the other player drew stays between them and their deck.
fn public(event: Event) -> Event {
    match event {
        Event::Draw { seat: CRAB, .. } => Event::Draw {
            seat: CRAB,
            card: None,
        },
        event => event,
    }
}

impl Match {
    pub fn new(setup: Setup) -> Result<Self> {
        let lib = Library::standard();
        let mut lists = vec![];
        for &deck in &setup.decks {
            let deck = lib.decks.get(deck).context("Choose a deck from the list")?;
            lists.push(&*deck.cards);
        }
        let first = (setup.seed & 1) as u8;
        let mut game = Self {
            g: Riptide::new(lib, [lists[0], lists[1]], first, setup.seed),
            decks: setup.decks,
            seed: setup.seed,
            steps: vec![],
            search: None,
        };
        for plan in &setup.moves {
            game.play(plan)?;
        }
        Ok(game)
    }

    pub fn view(&self) -> Value {
        let g = &self.g;
        let side = |seat: u8| {
            let p = &g.players[usize::from(seat)];
            let creature = |u: &Perm| {
                let charms = g.players.iter().flat_map(|p| p.field.iter());
                let charms: Vec<_> = charms.filter(|c| c.host == u.uid).map(|c| c.def).collect();
                json!({"id": Who::Card(u.uid), "card": u.def, "attack": u.power(), "health": u.left(),
                    "max": u.toughness(), "keys": keys(u.abilities()), "tapped": u.tapped, "frozen": u.frozen,
                    "held": u.held, "asleep": u.fresh && !u.has(Keys::HASTE),
                    "ready": u.may_attack(), "attacking": u.attacking,
                    "blocks": (u.blocks != 0).then_some(Who::Card(u.blocks)), "charms": charms})
            };
            let board: Vec<_> = p.creatures().map(creature).collect();
            let charms = p.field.iter().filter(|c| !c.creature());
            let charms: Vec<_> = charms
                .map(|c| {
                    json!({"id": Who::Card(c.uid), "card": c.def,
                        "host": (c.host != 0).then_some(Who::Card(c.host))})
                })
                .collect();
            let hand: Vec<_> = (p.hand.iter())
                .map(|c| (seat == YOU || c.known).then(|| json!({"card": c.def})))
                .collect();
            let lands: Vec<_> = (g.lib.lands.iter().enumerate())
                .filter(|&(i, _)| p.lands[i] > 0)
                .map(|(i, card)| json!({"card": card, "n": p.lands[i], "open": p.open[i]}))
                .collect();
            json!({"deck": self.decks[usize::from(seat)], "health": p.life, "board": board, "charms": charms,
                "hand": hand, "lands": lands, "land": p.land(), "mana": p.mana(), "landed": p.landed,
                "left": p.deck.len(), "grave": p.grave.to_vec(), "again": p.again})
        };
        // The computer's options would reveal its hand.
        let yours = g.actor() == Some(YOU);
        let actions: Vec<_> = if yours {
            legal(g).iter().map(|&a| one(g, a)).collect()
        } else {
            vec![]
        };
        let phase = match g.step {
            Step::Opening => "opening",
            Step::Over => "over",
            _ => "main",
        };
        let stack: Vec<_> = (g.stack.iter())
            .map(|i| {
                json!({"id": Who::Item(i.uid), "seat": i.seat, "card": i.def, "ability": i.ability.is_some(),
                    "from": (i.this != 0).then_some(Who::Card(i.this)), "aims": i.aims.iter().flatten().collect::<Vec<_>>()})
            })
            .collect();
        let choice = match g.choice {
            _ if !yours => Value::Null,
            Choice::None => Value::Null,
            Choice::Discard(n) => json!({"type": "discard", "left": n}),
            Choice::Scry { left, .. } => json!({"type": "scry", "left": left}),
            Choice::Sacrifice => json!({"type": "sacrifice", "left": 1}),
            Choice::Aim(item) => json!({"type": "aim", "left": 1, "card": item.def}),
        };
        json!({"odds": odds(g), "turn": g.turn, "phase": phase, "step": g.step, "asking": g.asking,
            "naming": yours && naming(g), "side": g.side, "first": g.first, "actor": g.actor(),
            "outcome": g.outcome, "stack": stack, "choice": choice, "fog": g.fog,
            "you": side(YOU), "crab": side(CRAB), "actions": actions, "moves": self.steps.len()})
    }

    /// `plan` holds places in the list of legal moves, one for each that
    /// belongs to this step.
    fn play(&mut self, plan: &[usize]) -> Result<Value> {
        let before = self.g;
        let seat = before.actor().context("The match is over")?;
        ensure!(!plan.is_empty(), "Choose a move");
        let (mut events, mut actions) = (vec![], vec![]);
        let mut g = before;
        for (i, &index) in plan.iter().enumerate() {
            let follows = i == 0 || g.actor() == Some(seat) && naming(&g) && g.step == before.step;
            ensure!(follows, "One move at a time");
            let action = legal(&g).get(index).copied();
            let action = action.context("That move is not available")?;
            g.apply(action, &mut events);
            actions.push(action);
        }
        // Half an attack is none. The rest of it stays at home.
        if naming(&before) && g.actor() == Some(seat) && naming(&g) && g.step == before.step {
            g.apply(Action::Pass, &mut events);
            actions.push(Action::Pass);
        }
        while g.actor() == Some(YOU) && g.asking && g.choice == Choice::None {
            if matters(&g) {
                break;
            }
            g.apply(Action::Pass, &mut events);
        }
        let secret = seat == CRAB && matches!(before.choice, Choice::Scry { .. });
        let action = if secret {
            Value::Null
        } else {
            label(&before, &actions)
        };
        self.g = g;
        self.steps.push(Move {
            before,
            plan: actions,
        });
        self.search = None;
        let events: Vec<_> = events.into_iter().map(public).collect();
        Ok(
            json!({"seat": seat, "plan": plan, "action": action, "events": events, "view": self.view()}),
        )
    }

    /// Your move, by positions in the list of legal moves.
    pub fn act(&mut self, plan: &[usize]) -> Result<Value> {
        ensure!(self.g.actor() == Some(YOU), "Wait for the crab");
        self.play(plan)
    }

    /// All attackers, or all blockers with whom they stop, at once.
    pub fn declare(&mut self, pairs: &[(String, Option<String>)]) -> Result<Value> {
        ensure!(self.g.actor() == Some(YOU), "Wait for the crab");
        ensure!(naming(&self.g), "Nobody is being named now");
        let (mut g, mut plan) = (self.g, vec![]);
        let id = |uid: u16| format!("u{uid}");
        let wanted = |a: &Action| match *a {
            Action::Attack(uid) => pairs.iter().any(|(u, _)| *u == id(uid)),
            Action::Block(uid, to) => {
                (pairs.iter()).any(|(u, a)| *u == id(uid) && *a == Some(id(to)))
            }
            _ => false,
        };
        while naming(&g) && g.step == self.g.step {
            let legal = legal(&g);
            // In the order they stand, whatever order they were clicked in.
            let next = legal.iter().position(wanted);
            let index = next.or_else(|| legal.iter().position(|a| *a == Action::Pass));
            let index = index.context("There is no way to go on")?;
            plan.push(index);
            g.apply(legal[index], &mut ());
            if next.is_none() {
                break;
            }
        }
        self.play(&plan)
    }

    /// Consider the current position for a while, whoever is to move. Repeated
    /// calls continue the same search. Returns the iterations spent so far.
    pub fn think(&mut self, iterations: usize) -> Result<u32> {
        let seat = self.g.actor().context("The match is over")?;
        let seed = self.seed.wrapping_add(self.steps.len() as u64 * 7919);
        let search = self
            .search
            .get_or_insert_with(|| Search::new(self.g, seat.into(), seed, Settings::default()));
        search.run(iterations);
        Ok(search.iterations())
    }

    /// The computer's favorite move from the thinking done so far.
    fn favorite(&mut self) -> Result<Vec<usize>> {
        if self.search.is_none() {
            self.think(1)?;
        }
        let search = self.search.as_ref().context("Think first")?;
        let step = self.g.step;
        let line = if naming(&self.g) {
            search.line(|g| naming(g) && g.step == step)
        } else {
            search.best().into_iter().collect()
        };
        let (mut g, mut plan) = (self.g, vec![]);
        for action in line {
            let index = legal(&g).iter().position(|&a| a == action);
            plan.push(index.context("No such move")?);
            g.apply(action, &mut ());
        }
        Ok(plan)
    }

    /// Play the computer's favorite move.
    pub fn respond(&mut self) -> Result<Value> {
        ensure!(self.g.actor() == Some(CRAB), "It is your move");
        let plan = self.favorite()?;
        let search = self.search.as_ref().context("Think first")?;
        let lines = search.lines();
        let rival = lines.get(1).filter(|l| l.visits > 0);
        let thought = json!({"gap": rival.map(|l| lines[0].value - l.value),
            "rival": rival.map(|l| self.gesture(l.action))});
        let mut step = self.play(&plan)?;
        step["thought"] = thought;
        Ok(step)
    }
    /// Where a move would have started and gone, without naming any card.
    fn gesture(&self, action: Action) -> Value {
        match action {
            Action::Cast(i, aims) => json!({"hand": i, "to": aims[0]}),
            Action::Land(i) => json!({"hand": i}),
            Action::Use(uid, aims) => json!({"from": Who::Card(uid), "to": aims[0]}),
            Action::Attack(uid) => json!({"from": Who::Card(uid)}),
            Action::Block(uid, to) => json!({"from": Who::Card(uid), "to": Who::Card(to)}),
            _ => json!({}),
        }
    }

    /// Let the computer play both seats to the end, thinking equally long about
    /// every move. Returns the steps, to resume from.
    pub fn finish(&mut self, iterations: usize) -> Result<Vec<Vec<usize>>> {
        let mut moves = vec![];
        while self.g.actor().is_some() {
            self.think(iterations)?;
            let plan = self.favorite()?;
            self.play(&plan)?;
            moves.push(plan);
        }
        Ok(moves)
    }

    /// Your decisions that offered a real choice.
    pub fn decisions(&self) -> Vec<usize> {
        let steps = self.steps.iter().enumerate();
        let yours = steps.filter(|(_, s)| {
            s.before.actor() == Some(YOU)
                && s.before.step != Step::Opening
                && legal(&s.before).len() > 1
        });
        yours.map(|(i, _)| i).collect()
    }

    /// Rank the moves at an earlier step of yours, or at the decision you face
    /// now. It judges from your seat, without the cards you cannot see.
    pub fn rank(&self, step: Option<usize>) -> Result<Ranking> {
        let step = step.unwrap_or(self.steps.len());
        let (g, played) = match self.steps.get(step) {
            Some(s) => (s.before, Some(&s.plan)),
            None if step == self.steps.len() => (self.g, None),
            None => bail!("No such decision"),
        };
        ensure!(g.actor() == Some(YOU), "That is not your decision");
        let played = played.map(|plan| name(&g, plan));
        let mut options: Vec<(Vec<Action>, f32)> = if naming(&g) {
            plans(&g)
        } else {
            legal(&g).into_iter().map(|a| (vec![a], 0.)).collect()
        };
        // The most tempting first. The one that was played always takes part.
        let was = |plan: &[Action]| played.as_deref() == Some(&name(&g, plan));
        if naming(&g) {
            options.sort_by(|(p, a), (q, b)| was(q).cmp(&was(p)).then(b.total_cmp(a)));
        }
        let (mut seen, mut moves) = (vec![], vec![]);
        let seed = self.seed.wrapping_add(step as u64 * 7919);
        for (plan, _) in options {
            let id = name(&g, &plan);
            if seen.contains(&id) || naming(&g) && moves.len() == PLANS {
                continue;
            }
            seen.push(id);
            let (mut next, mut keys) = (g, vec![]);
            for &action in &plan {
                keys.push(next.key(action));
                next.apply(action, &mut ());
            }
            let search = Search::planned(g, YOU.into(), seed, Settings::default(), keys);
            moves.push((plan, search));
        }
        Ok(Ranking {
            step,
            g,
            played,
            moves,
        })
    }
}

/// A single legal move for the page to offer.
fn one(g: &Riptide, action: Action) -> Value {
    let mut out = match action {
        Action::Attack(uid) => json!({"type": "attack", "from": shown(g, Who::Card(uid))}),
        Action::Block(uid, to) => {
            json!({"type": "block", "from": shown(g, Who::Card(uid)), "to": shown(g, Who::Card(to))})
        }
        Action::Pass if naming(g) => json!({"type": "pass", "step": g.step, "asked": false}),
        action => detail(g, &[action]),
    };
    out["id"] = json!(name(g, &[action]));
    out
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
        let moves: Vec<_> = (rows.iter())
            .map(|(plan, search)| {
                json!({"id": name(&self.g, plan), "action": label(&self.g, plan),
                    "value": search.value(), "visits": search.iterations()})
            })
            .collect();
        json!({"step": self.step, "turn": self.g.turn, "played": self.played, "moves": moves})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(seed: u64) -> Setup {
        Setup {
            decks: [seed as usize % 5, (seed as usize / 2 + 1) % 5],
            seed,
            moves: vec![],
        }
    }

    #[test]
    fn a_saved_match_resumes_exactly() -> Result<()> {
        let mut game = Match::new(setup(77))?;
        let moves = game.finish(30)?;
        assert_eq!(game.view()["phase"], "over");
        let (half, rest) = moves.split_at(moves.len() / 2);
        let mut resumed = Match::new(Setup {
            moves: half.to_vec(),
            ..setup(77)
        })?;
        assert_eq!(resumed.finish(30)?, rest);
        assert_eq!(resumed.view(), game.view());
        assert!(
            Match::new(Setup {
                moves: vec![vec![999]],
                ..setup(1)
            })
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn nothing_about_the_other_hand_reaches_the_page() -> Result<()> {
        for seed in 0..12 {
            let mut game = Match::new(setup(seed))?;
            while let Some(seat) = game.g.actor() {
                game.think(4)?;
                let step = if seat == YOU {
                    let plan = game.favorite()?;
                    game.act(&plan)?
                } else {
                    assert_eq!(game.view()["actions"], json!([]));
                    game.respond()?
                };
                for event in step["events"].as_array().unwrap() {
                    if event["event"] == "draw" {
                        assert_eq!(event["card"].is_null(), event["seat"] == CRAB);
                    }
                }
                let hand = step["view"]["crab"]["hand"].as_array().unwrap();
                for (shown, card) in hand.iter().zip(game.g.players[1].hand.iter()) {
                    assert_eq!(shown.is_null(), !card.known);
                }
                // Nor may the odds change with cards only the crab can see.
                let mut other = game.g;
                for card in other.players[1].hand.iter_mut().filter(|c| !c.known) {
                    card.def = CardId(0);
                }
                assert_eq!(odds(&other), odds(&game.g));
            }
        }
        Ok(())
    }

    #[test]
    fn a_whole_attack_is_one_move_and_is_ranked_as_one() -> Result<()> {
        let mut found = [0; 2];
        for seed in 0..10 {
            let mut game = Match::new(setup(seed))?;
            game.finish(25)?;
            for step in game.decisions() {
                let g = game.steps[step].before;
                let mut ranking = game.rank(Some(step))?;
                ranking.run(6);
                let view = ranking.view();
                let moves = view["moves"].as_array().unwrap();
                let ids: std::collections::HashSet<_> =
                    moves.iter().map(|m| m["id"].as_str().unwrap()).collect();
                assert_eq!(ids.len(), moves.len());
                assert!(ids.contains(view["played"].as_str().unwrap()));
                assert!(moves.iter().all(|m| m["visits"] == 6));
                if naming(&g) {
                    assert!(moves.len() <= PLANS);
                    let kind = usize::from(g.step == Step::Block);
                    assert_eq!(moves[0]["action"]["type"], ["attack", "block"][kind]);
                    let all = moves
                        .iter()
                        .map(|m| m["action"]["units"].as_array().unwrap().len());
                    found[kind] = found[kind].max(all.max().unwrap());
                }
            }
        }
        assert!(found[0] > 2 && found[1] > 1, "{found:?}");
        Ok(())
    }

    #[test]
    fn attackers_are_named_in_any_order() -> Result<()> {
        for seed in 0..40 {
            let mut game = Match::new(setup(seed))?;
            while let Some(seat) = game.g.actor() {
                if seat == YOU && naming(&game.g) && game.g.step == Step::Attack {
                    let mut ids: Vec<_> = (legal(&game.g).iter())
                        .filter_map(|a| match a {
                            Action::Attack(uid) => Some((format!("u{uid}"), None)),
                            _ => None,
                        })
                        .collect();
                    if ids.len() > 1 {
                        ids.reverse();
                        let step = game.declare(&ids)?;
                        let named = step["action"]["units"].as_array().unwrap();
                        assert_eq!(named.len(), ids.len());
                        return Ok(());
                    }
                }
                let plan = game.favorite()?;
                game.play(&plan)?;
            }
        }
        panic!("nobody ever had two attackers");
    }

    #[test]
    fn you_are_asked_only_when_it_could_matter() -> Result<()> {
        let (mut asked, mut moves) = (0, 0);
        for seed in 0..12 {
            let mut game = Match::new(setup(seed))?;
            while let Some(seat) = game.g.actor() {
                if seat == YOU {
                    moves += 1;
                    if game.g.asking {
                        asked += 1;
                        assert!(matters(&game.g));
                    }
                }
                game.think(8)?;
                let plan = game.favorite()?;
                game.play(&plan)?;
            }
        }
        assert!(asked > 10 && asked * 3 < moves, "{asked} of {moves}");
        Ok(())
    }
}
