//! What a person at the table would remark on. The match reports each event as
//! it happens. This picks out the few that matter and says what they were
//! about, so that the page can react to the match instead of to the clock.
//!
//! `who` made the move, or is the side the moment is about when nobody moved.
//! Units say which side they belong to.
//!
//! Nothing here shows the computer's hidden cards. A moment marked `private`
//! depends on cards in your hand, which the computer cannot know either.
use super::{brain, rules::Event, *};
use crate::search::{Game, Search, Settings};
use rand::{SeedableRng, rngs::StdRng};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
};

const YOU: u8 = 0;
const CRAB: u8 = 1;

/// What a unit has done since it arrived.
#[derive(Clone, Copy, Debug, Default)]
struct Life {
    since: u16,
    kills: u8,
    damage: i16,
}

/// The match so far, as far as later moments depend on it.
#[derive(Debug)]
pub struct Story {
    lives: HashMap<u16, Life>,
    /// Your card that would hurt the computer most next turn, and how badly.
    dread: Option<(CardId, f32)>,
    /// The worst odds of each side since the match last changed hands.
    low: [f32; 2],
    /// Whose board could already win when the last turn ended.
    looming: [bool; 2],
    /// Both heroes when this turn began, until one of them has a close call.
    calm: [Option<i16>; 2],
    /// The card whose effects a later choice belongs to.
    source: Option<CardId>,
}

#[derive(Default)]
struct Moments(Vec<(f32, Value)>);
impl Moments {
    fn add(&mut self, kind: &str, who: u8, weight: f32, about: Value) {
        let mut moment = about;
        moment["kind"] = json!(kind);
        moment["who"] = json!(["you", "crab"][usize::from(who)]);
        moment["weight"] = json!(round(weight.clamp(0., 1.)));
        self.0.push((weight, moment));
    }
    fn sorted(mut self) -> Vec<Value> {
        self.0.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.0.into_iter().map(|(_, moment)| moment).collect()
    }
}

fn round(x: f32) -> f64 {
    (f64::from(x) * 100.).round() / 100.
}

/// Your chance to win at a glance.
pub fn odds(g: &Duel) -> f32 {
    let mut scores = vec![];
    g.scores(&mut scores);
    scores[usize::from(YOU)]
}

fn seat_of(g: &Duel, who: Who) -> Option<u8> {
    match who {
        Who::Hero(seat) => Some(seat),
        Who::Unit(uid) => g.find(uid).map(|(seat, _)| seat),
    }
}

fn show(g: &Duel, who: Who) -> Value {
    let card = match who {
        Who::Hero(_) => None,
        Who::Unit(uid) => g.unit(uid).map(|u| u.def),
    };
    json!({"id": who, "seat": seat_of(g, who), "card": card})
}

fn worth(g: &Duel, who: Who) -> f32 {
    let place = match who {
        Who::Hero(_) => None,
        Who::Unit(uid) => g.find(uid),
    };
    place.map_or(0., |(seat, slot)| brain::worth(g, seat, slot))
}

/// Damage this side's board could do to a hero nobody guards.
fn punch(g: &Duel, seat: u8) -> i16 {
    let p = g.player(seat);
    if g.player(1 - seat).walls() || g.player(1 - seat).immune {
        return 0;
    }
    let units = p.board.iter().enumerate().map(|(slot, u)| {
        let swings = 1 + i16::from(u.has(Keys::FLURRY));
        let able = !u.frozen && !u.has(Keys::ROOTED);
        i16::from(able) * swings * g.power(seat, slot)
    });
    let weapon = i16::from(p.armed() && !p.frozen) * (p.weapon.attack + p.edge);
    units.sum::<i16>() + weapon
}

/// The computer's own fear, from the lists both players know. It looks at each
/// card you could hold and plays it in the way that hurts most.
fn dread(g: &Duel) -> Option<(CardId, f32)> {
    let mut rng = StdRng::seed_from_u64(g.turn.into());
    let mut guess = *g;
    guess.redeal(usize::from(CRAB), &mut rng);
    let you = guess.player(YOU);
    let slot = you.hand.iter().position(|c| c.origin == Origin::Deck)?;
    let mut cards: Vec<CardId> = you.deck.to_vec();
    cards.extend(
        you.hand
            .iter()
            .filter(|c| c.origin == Origin::Deck)
            .map(|c| c.def),
    );
    cards.sort_unstable();
    cards.dedup();
    let before = odds(&guess);
    let mut worst: Option<(CardId, f32)> = None;
    for card in cards {
        let mut world = guess;
        world.players[usize::from(YOU)].hand[slot].def = card;
        let mut actions = vec![];
        world.actions(&mut actions);
        let plays = actions
            .iter()
            .filter(|a| matches!(a, Action::Play(i, ..) if usize::from(*i) == slot));
        for &play in plays {
            let mut after = world;
            after.apply(play, &mut ());
            let harm = odds(&after) - before;
            if worst.is_none_or(|(_, most)| harm > most) {
                worst = Some((card, harm));
            }
        }
    }
    worst.filter(|(_, harm)| *harm > 0.12)
}

impl Story {
    pub fn new(g: &Duel) -> Self {
        Self {
            lives: HashMap::new(),
            dread: None,
            low: [0.5; 2],
            looming: [false; 2],
            calm: [0, 1].map(|s| Some(g.player(s).effective())),
            source: None,
        }
    }

    /// Follow one step. `hidden` is for a move whose card must not be named.
    pub fn watch(
        &mut self,
        before: &Duel,
        action: Action,
        hidden: bool,
        events: &[Event],
        after: &Duel,
    ) -> Vec<Value> {
        let mut out = Moments::default();
        let me = before.side;
        let open = after.outcome == Outcome::Open;
        match action {
            Action::Play(i, ..) => {
                let card = before.player(me).hand[usize::from(i)].def;
                self.source = (!hidden).then_some(card);
            }
            Action::Power(_) => self.source = Some(before.player(me).power),
            Action::Pick(_) => {}
            Action::Keep(_) | Action::Attack(..) | Action::End => self.source = None,
        }
        let fight = match action {
            Action::Attack(from, to) => Some((from, to)),
            _ => None,
        };
        // What it did in its last fight does not make it an old friend.
        self.losses(&mut out, before, fight, events, after);
        for event in events {
            match *event {
                Event::Damage { to, n } => {
                    if let Some(Who::Unit(uid)) = other(fight, to) {
                        self.lives.entry(uid).or_default().damage += n;
                    }
                }
                Event::Death { unit, .. } => {
                    if let Some(Who::Unit(uid)) = other(fight, unit) {
                        self.lives.entry(uid).or_default().kills += 1;
                    }
                }
                Event::Burn { seat, card } => out.add("burn", seat, 0.5, json!({"card": card})),
                Event::Fatigue { seat, n: 1 } => out.add("empty", seat, 0.5, json!({})),
                _ => {}
            }
        }
        if let Action::Attack(from, to @ Who::Unit(_)) = action {
            let lost = |who| worth(before, who) - worth(after, who);
            let gain = lost(to) - lost(from);
            if gain.abs() >= 3. {
                let about = json!({"attacker": show(before, from), "defender": show(before, to),
                    "gain": round(gain)});
                out.add("trade", me, gain.abs() / 12., about);
            }
        }
        for seat in [YOU, CRAB] {
            let left = after.player(seat).effective();
            let calm = self.calm[usize::from(seat)];
            if open && calm.is_some_and(|calm| calm - left >= 5) && left <= 5 {
                self.calm[usize::from(seat)] = None;
                let weight = 0.6 + 0.08 * f32::from(5 - left);
                out.add("close", 1 - seat, weight, json!({"health": left}));
            }
        }
        let (was, now) = (odds(before), odds(after));
        if let Action::Play(i, ..) = action
            && me == YOU
            && let Some((card, harm)) = self.dread
            && before.player(me).hand[usize::from(i)].def == card
        {
            self.dread = None;
            out.add("dreaded", YOU, 0.4 + 1.5 * harm, json!({"card": card}));
        }
        let turned = after.turn != before.turn;
        if open && !turned && !matches!(action, Action::Keep(_)) && (now - was).abs() >= 0.15 {
            let card = match action {
                Action::Attack(from, _) => show(before, from)["card"].clone(),
                _ => json!(self.source),
            };
            let about = json!({"from": round(was), "to": round(now), "card": card});
            out.add("swing", me, 2.5 * (now - was).abs(), about);
        }
        if open && turned {
            self.pass(&mut out, before, after);
        }
        for p in &after.players {
            for u in p.board.iter() {
                let life = self.lives.entry(u.uid).or_default();
                if life.since == 0 {
                    life.since = after.turn;
                }
            }
        }
        self.lives.retain(|&uid, _| after.find(uid).is_some());
        out.sorted()
    }

    fn losses(
        &self,
        out: &mut Moments,
        before: &Duel,
        fight: Option<(Who, Who)>,
        events: &[Event],
        after: &Duel,
    ) {
        let died = |e: &Event| match *e {
            Event::Death { unit, card } => seat_of(before, unit).map(|seat| (unit, card, seat)),
            _ => None,
        };
        let dead: Vec<_> = events.iter().filter_map(died).collect();
        let unit = |&(unit, card, seat): &(Who, CardId, u8)| json!({"id": unit, "card": card, "seat": seat});
        if dead.len() >= 3 {
            let killed: Vec<_> = dead.iter().map(unit).collect();
            let about = json!({"card": self.source, "killed": killed});
            out.add("wipe", before.side, 0.3 + 0.1 * dead.len() as f32, about);
        }
        for lost in &dead {
            let Who::Unit(uid) = lost.0 else { continue };
            let life = self.lives.get(&uid).copied().unwrap_or_default();
            let turns = after.turn.saturating_sub(life.since) / 2;
            let weight = 0.2 * f32::from(life.kills)
                + 0.02 * f32::from(life.damage)
                + 0.06 * f32::from(turns)
                + 0.03 * worth(before, lost.0);
            if weight >= 0.55 {
                let by = match other(fight, lost.0) {
                    Some(who) => show(before, who),
                    None => json!({"card": self.source}),
                };
                let about = json!({"unit": unit(lost), "by": by, "kills": life.kills,
                    "damage": life.damage, "turns": turns});
                out.add("fall", before.side, weight, about);
            }
        }
    }

    /// The turn has gone to the other side.
    fn pass(&mut self, out: &mut Moments, before: &Duel, after: &Duel) {
        let me = before.side;
        self.calm = [0, 1].map(|s| Some(after.player(s).effective()));
        let yours = odds(after);
        for (seat, now) in [(YOU, yours), (CRAB, 1. - yours)] {
            let low = &mut self.low[usize::from(seat)];
            *low = low.min(now);
            if now >= 0.6 && *low <= 0.3 {
                let about = json!({"from": round(*low), "to": round(now)});
                out.add("turnaround", seat, 0.5 + now - *low, about);
                *low = now;
            }
            let (damage, health) = (punch(after, seat), after.player(1 - seat).effective());
            let looming = damage >= health;
            if looming && !self.looming[usize::from(seat)] {
                let about = json!({"damage": damage, "health": health});
                out.add("threat", seat, 0.75, about);
            }
            self.looming[usize::from(seat)] = looming;
        }
        if me == CRAB {
            self.dread = dread(after);
            if let Some((card, harm)) = self.dread
                && harm >= 0.2
            {
                out.add("fear", CRAB, 1.2 * harm, json!({"card": card}));
            }
            return;
        }
        if let Some((card, harm)) = self.dread.take()
            && harm >= 0.2
        {
            out.add("relief", CRAB, harm, json!({"card": card}));
        }
        let mana = before.player(YOU).mana;
        if mana >= 2 {
            let mut actions = vec![];
            before.actions(&mut actions);
            let was = odds(before);
            let gain = |&play: &Action| {
                let mut next = *before;
                next.apply(play, &mut ());
                (odds(&next) - was, play)
            };
            let plays = actions.iter().filter(|a| matches!(a, Action::Play(..)));
            let best = plays.map(gain).max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((gain, Action::Play(i, ..))) = best
                && gain >= 0.04
            {
                let card = before.player(YOU).hand[usize::from(i)].def;
                let about = json!({"mana": mana, "card": card, "private": true});
                out.add("unspent", YOU, 0.08 * f32::from(mana), about);
            }
        }
    }
}

/// The other one in a fight.
fn other(fight: Option<(Who, Who)>, who: Who) -> Option<Who> {
    fight.and_then(|(a, b)| {
        if who == b {
            Some(a)
        } else {
            (who == a).then_some(b)
        }
    })
}

/// Two positions with the same mark offer the same ways to win this turn.
fn mark(g: &Duel) -> u64 {
    let mut h = DefaultHasher::new();
    for p in &g.players {
        (p.health, p.armor, p.mana, p.powered, p.swings, p.frozen).hash(&mut h);
        (
            p.weapon.attack,
            p.weapon.durability,
            p.fleeting,
            p.secrets.len(),
        )
            .hash(&mut h);
        for u in p.board.iter() {
            (u.uid, u.health, u.attack, u.fleeting, u.swings).hash(&mut h);
            (u.frozen, u.abilities().bits()).hash(&mut h);
        }
        for c in p.hand.iter() {
            (c.def.0, c.origin == Origin::Deck).hash(&mut h);
        }
    }
    h.finish()
}

/// A way to win this turn that works whatever the hidden cards and dice say.
/// It gives up after a while, so None means that none was found.
pub fn win(g: &Duel) -> Option<Vec<Action>> {
    let seat = usize::from(g.actor()?);
    let mut rng = StdRng::seed_from_u64(g.turn.into());
    let deals: Vec<Duel> = (0..8)
        .map(|_| {
            let mut deal = *g;
            deal.redeal(seat, &mut rng);
            deal
        })
        .collect();
    let mut hunt = Hunt {
        deals: &deals,
        seen: HashSet::new(),
        budget: 4000,
        line: vec![],
        keys: vec![],
    };
    hunt.dive(deals[0]).then_some(hunt.line)
}

struct Hunt<'a> {
    deals: &'a [Duel],
    seen: HashSet<u64>,
    budget: u32,
    line: Vec<Action>,
    keys: Vec<u64>,
}
impl Hunt<'_> {
    fn dive(&mut self, g: Duel) -> bool {
        let mut actions = vec![];
        g.actions(&mut actions);
        let mut hunches = vec![];
        g.instinct(&actions, &mut hunches);
        let mut order: Vec<usize> = (0..actions.len()).collect();
        order.sort_by(|&a, &b| hunches[b].total_cmp(&hunches[a]));
        for i in order {
            if actions[i] == Action::End {
                continue;
            }
            if self.budget == 0 {
                return false;
            }
            self.budget -= 1;
            let mut next = g;
            let mut events: Vec<Event> = vec![];
            next.apply(actions[i], &mut events);
            // Counting on the next card is hope, not a plan.
            let lucky = |e: &Event| matches!(e, Event::Draw { seat, .. } | Event::Gain { seat, .. } if *seat == g.side);
            if events.iter().any(lucky) && next.outcome == Outcome::Open {
                continue;
            }
            self.line.push(actions[i]);
            self.keys.push(g.key(actions[i]));
            let done = match next.outcome {
                Outcome::Won(seat) => seat == g.side && self.certain(g.side),
                Outcome::Draw => false,
                Outcome::Open => self.seen.insert(mark(&next)) && self.dive(next),
            };
            if done {
                return true;
            }
            self.line.pop();
            self.keys.pop();
        }
        false
    }

    fn certain(&self, seat: u8) -> bool {
        self.deals.iter().all(|deal| {
            let mut g = *deal;
            for &key in &self.keys {
                let mut actions = vec![];
                g.actions(&mut actions);
                let Some(&action) = actions.iter().find(|&&a| g.key(a) == key) else {
                    return false;
                };
                g.apply(action, &mut ());
                if g.outcome != Outcome::Open {
                    break;
                }
            }
            g.outcome == Outcome::Won(seat)
        })
    }
}

/// A second look at the turn you just ended. It can think in slices.
pub struct Recap {
    looks: Vec<Look>,
    pairs: Vec<Pair>,
    missed: Option<(Duel, Vec<Action>)>,
    seed: u64,
}
struct Look {
    g: Duel,
    played: Action,
    search: Search<Duel>,
}
/// What you did next to what you might have done, on the same hidden cards.
struct Pair {
    g: Duel,
    played: Action,
    instead: Action,
    /// Whether the other move is the one that looked best.
    better: bool,
    searches: [Search<Duel>; 2],
}

impl Recap {
    pub fn new(turn: &[(Duel, Action)], won: bool, seed: u64) -> Self {
        let looks = turn
            .iter()
            .enumerate()
            .filter(|(_, (g, _))| {
                let mut actions = vec![];
                g.actions(&mut actions);
                actions.len() > 1
            })
            .map(|(i, &(g, played))| Look {
                g,
                played,
                search: Search::new(g, YOU.into(), seed + i as u64, Settings::default()),
            })
            .collect();
        let missed = (!won)
            .then(|| turn.iter().find_map(|(g, _)| Some((*g, win(g)?))))
            .flatten();
        Self {
            looks,
            pairs: vec![],
            missed,
            seed,
        }
    }

    pub fn run(&mut self, iterations: usize) {
        for look in self.looks.iter_mut().filter(|_| self.pairs.is_empty()) {
            look.search.run(iterations);
        }
        for pair in &mut self.pairs {
            for search in &mut pair.searches {
                search.run(iterations);
            }
        }
    }

    /// Settle on the few decisions that look remarkable, to judge them fairly.
    pub fn focus(&mut self) {
        let mut found: Vec<(f64, Pair)> = vec![];
        for (i, look) in self.looks.iter().enumerate() {
            let g = look.g;
            let lines = look.search.lines();
            let value = |key| {
                let line = lines.iter().find(|l| g.key(l.action) == key);
                line.map_or(0., |l| l.value)
            };
            let (played, best) = (g.key(look.played), lines[0].action);
            let better = g.key(best) != played;
            let instead = if better {
                best
            } else {
                // A move is only clever if it was not the obvious one.
                let mut actions = vec![];
                g.actions(&mut actions);
                let mut hunches = vec![];
                g.instinct(&actions, &mut hunches);
                let top = |a: &usize, b: &usize| hunches[*a].total_cmp(&hunches[*b]);
                let obvious = actions[(0..actions.len()).max_by(top).unwrap_or(0)];
                if g.key(obvious) == played {
                    continue;
                }
                obvious
            };
            let gap = (value(g.key(instead)) - value(played)).abs();
            let seed = self.seed ^ (i as u64 + 1);
            let search = |a| Search::committed(g, YOU.into(), seed, Settings::default(), a);
            let searches = [search(look.played), search(instead)];
            let played = look.played;
            found.push((
                gap,
                Pair {
                    g,
                    played,
                    instead,
                    better,
                    searches,
                },
            ));
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.pairs = found.into_iter().take(3).map(|(_, pair)| pair).collect();
    }

    pub fn moments(&self, describe: &dyn Fn(&Duel, Action) -> Value) -> Vec<Value> {
        let mut out = Moments::default();
        let held = |a: &Action| matches!(a, Action::Play(..) | Action::Pick(_));
        if let Some((g, line)) = &self.missed {
            let mut at = *g;
            let mut moves = vec![];
            for &action in line {
                moves.push(describe(&at, action));
                at.apply(action, &mut ());
            }
            let private = line.iter().any(held);
            out.add(
                "missed_win",
                YOU,
                1.,
                json!({"moves": moves, "private": private}),
            );
        }
        for pair in &self.pairs {
            let [played, instead] = [0, 1].map(|i| pair.searches[i].value());
            let loss = instead - played;
            let (kind, about) = if pair.better && loss >= 0.08 {
                let best = describe(&pair.g, pair.instead);
                // You have shown the card if you only aimed it elsewhere.
                let card = |a: Action| match a {
                    Action::Play(i, ..) => Some(pair.g.player(YOU).hand[usize::from(i)].def),
                    _ => None,
                };
                let shown = card(pair.instead).is_some() && card(pair.instead) == card(pair.played);
                let private = held(&pair.instead) && !shown;
                (
                    "mistake",
                    json!({"best": best, "cost": round(loss as f32), "private": private}),
                )
            } else if !pair.better && -loss >= 0.08 {
                ("brilliant", json!({"gain": round(-loss as f32)}))
            } else {
                continue;
            };
            let mut about = about;
            about["played"] = describe(&pair.g, pair.played);
            out.add(kind, YOU, 0.2 + 3. * loss.abs() as f32, about);
        }
        out.sorted()
    }
}
