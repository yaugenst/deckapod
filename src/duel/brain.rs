//! How the computer plays. Quick rules of thumb order the moves, a weighted
//! sum estimates who is ahead, and `search` does the actual thinking.
use super::{cards::*, *};
use crate::search::{self, Search, Settings};
use rand::{Rng, rngs::StdRng, seq::SliceRandom};

/// Estimated advantage in log-odds per unit of each feature in `measure`.
/// Fitted to self-play results by `deckapod duel tune`.
pub(super) const WEIGHTS: [f32; FEATURES] = [0.0649,-0.0918,0.0447,0.0698,-0.2675,0.0651,0.0497,0.4159,-0.0013,0.2842,0.6183,0.1358,-0.146,0.0646,0.7708,-0.03];
pub const FEATURES: usize = 16;

/// One side's features. The estimate uses the difference between the sides.
fn measure(g: &Duel, seat: u8) -> [f32; FEATURES] {
    let p = g.player(seat);
    let life = f32::from(p.effective().max(0));
    let mut f = [0.; FEATURES];
    f[0] = life;
    f[1] = life.min(15.).sqrt();
    for (slot, u) in p.board.iter().enumerate() {
        let attack = f32::from(g.power(seat, slot));
        let health = f32::from(u.health);
        let def = &g.lib[u.def];
        if !u.keys.contains(Keys::ROOTED) {
            f[2] += attack;
        }
        f[3] += health;
        f[4] += 1.;
        if u.keys.contains(Keys::GUARD) {
            f[5] += health;
        }
        if u.keys.contains(Keys::SHELL) {
            f[6] += attack + 1.;
        }
        f[7] += f32::from(u8::from(u.keys.contains(Keys::VENOM)));
        if u.keys.contains(Keys::DRAIN) {
            f[8] += attack;
        }
        if !u.silent {
            let engine = !def.on.is_empty() || def.aura.is_some();
            f[11] += f32::from(u8::from(engine));
            f[13] += f32::from(u8::from(
                !def.death.is_empty() || u.keys.contains(Keys::REGROW),
            ));
        }
    }
    f[9] = p.hand.len() as f32;
    f[10] = f32::from(p.crystals);
    f[12] = f32::from(u8::from(g.side == seat));
    // How much of the enemy's remaining life this board threatens per turn.
    let rival = f32::from(g.player(1 - seat).effective().max(1));
    f[14] = (f[2] / rival).min(1.5);
    f[15] = f32::from(u8::from(f[2] >= rival));
    f
}

pub fn features(g: &Duel) -> [f32; FEATURES] {
    let (a, b) = (measure(g, 0), measure(g, 1));
    std::array::from_fn(|i| a[i] - b[i])
}

pub fn estimate(g: &Duel, weights: &[f32; FEATURES]) -> f32 {
    let sum: f32 = features(g).iter().zip(weights).map(|(x, w)| x * w).sum();
    1. / (1. + (-sum).exp())
}

/// What a unit is worth on the board, in rough mana-free stat points.
fn worth(g: &Duel, seat: u8, slot: usize) -> f32 {
    let u = &g.player(seat).board[slot];
    let def = &g.lib[u.def];
    let extra = !u.silent && (!def.on.is_empty() || def.aura.is_some());
    f32::from(g.power(seat, slot))
        + 0.7 * f32::from(u.health)
        + 1.5 * f32::from(u8::from(extra))
        + 1.5 * f32::from(u8::from(u.keys.intersects(Keys::SHELL | Keys::VENOM)))
}

/// Total effect on one candidate, positive when good for the acting side.
fn appraise(g: &Duel, effects: &[Effect], seat: u8, this: u16, picked: Option<Who>) -> f32 {
    let amount = |n: Amount| f32::from(g.amount(n, seat, this));
    // The value of doing something to everything a target names.
    let over = |to: Target, value: &dyn Fn(Who) -> f32| -> f32 {
        match to {
            Target::Picked => picked.map_or(0., value),
            Target::Hero => value(Who::Hero(seat)),
            Target::EnemyHero => value(Who::Hero(1 - seat)),
            Target::All(f) => g
                .everyone(seat)
                .filter(|&w| g.fits(f, seat, this, w))
                .map(value)
                .sum(),
            Target::Random(f) => {
                let (n, sum) = g
                    .everyone(seat)
                    .filter(|&w| g.fits(f, seat, this, w))
                    .fold((0., 0.), |(n, sum), w| (n + 1., sum + value(w)));
                if n > 0. { sum / n } else { 0. }
            }
            Target::This | Target::It | Target::Neighbors => 1.,
        }
    };
    let unit = |who: Who| match who {
        Who::Unit(uid) => g.find(uid),
        Who::Hero(_) => None,
    };
    let foe = |s: u8| if s == seat { -1. } else { 1. };
    let lose = |who: Who| unit(who).map_or(0., |(s, i)| foe(s) * worth(g, s, i));
    let hit = |who: Who, n: f32| match who {
        Who::Hero(s) => {
            let life = f32::from(g.player(s).effective());
            if n >= life {
                foe(s) * 100.
            } else {
                foe(s) * n * (0.35 + 3. / life.max(4.))
            }
        }
        Who::Unit(uid) => g.find(uid).map_or(0., |(s, i)| {
            let u = &g.player(s).board[i];
            if u.keys.contains(Keys::SHELL) {
                foe(s) * 1.5
            } else if n >= f32::from(u.health) {
                // Removing exactly enough is better than wasting damage.
                foe(s) * (worth(g, s, i) + 1. - 0.3 * (n - f32::from(u.health)).min(5.))
            } else {
                foe(s) * 0.5 * n
            }
        }),
    };
    let mut total = 0.;
    for e in effects {
        total += match e {
            Effect::Damage { n, to } => {
                let n = amount(*n);
                over(*to, &|w| hit(w, n))
            }
            Effect::Heal { n, to } => {
                let n = amount(*n);
                over(*to, &|w| {
                    let missing = match unit(w) {
                        Some((s, i)) => {
                            let u = &g.player(s).board[i];
                            -foe(s) * f32::from(u.max - u.health)
                        }
                        None => match w {
                            Who::Hero(s) => -foe(s) * f32::from(HEALTH - g.player(s).health),
                            Who::Unit(_) => 0.,
                        },
                    };
                    0.5 * missing.clamp(-n, n)
                })
            }
            Effect::Armor(n) => 0.5 * amount(*n),
            Effect::Buff {
                attack,
                health,
                keys,
                fleeting,
                to,
            } => {
                let each = (amount(*attack) + amount(*health)) * if *fleeting { 0.5 } else { 1. }
                    + keys.bits().count_ones() as f32;
                over(*to, &|w| unit(w).map_or(0., |(s, _)| -foe(s) * each))
            }
            Effect::Destroy(to) => over(*to, &lose),
            Effect::Return(to) => over(*to, &|w| 0.6 * lose(w)),
            Effect::Freeze(to) => over(*to, &|w| {
                unit(w).map_or(0., |(s, i)| foe(s) * 0.5 * f32::from(g.power(s, i)))
            }),
            Effect::Silence(to) => over(*to, &|w| {
                unit(w).map_or(0., |(s, i)| {
                    let u = &g.player(s).board[i];
                    let def = &g.lib[u.def];
                    let gained = f32::from((u.attack - def.attack + u.max - def.health).max(0));
                    let text = u.keys.bits().count_ones() as f32
                        + f32::from(u8::from(!def.on.is_empty() || !def.death.is_empty()));
                    foe(s) * if u.silent { 0. } else { gained + 1.5 * text }
                })
            }),
            Effect::Draw(n) => {
                let room = (HAND - g.player(seat).hand.len().min(HAND)) as f32;
                2.2 * amount(*n).min(room).min(g.player(seat).deck.len() as f32)
            }
            Effect::Summon { card, n } => {
                let room = (BOARD - g.player(seat).board.len()) as f32;
                let def = &g.lib[card.id];
                let body = f32::from(def.attack) + 0.7 * f32::from(def.health);
                amount(*n).min(room) * body
            }
            Effect::Gain { n, .. } => 1.5 * amount(*n),
            Effect::Discover(_) => 2.2,
            Effect::Crystal(n) => 2.5 * f32::from(*n),
            Effect::Mana(_) => 0.2,
            Effect::Choose(modes) => modes
                .iter()
                .map(|m| appraise(g, &m.effects, seat, this, picked))
                .fold(f32::MIN, f32::max),
            Effect::Repeat { times, effects } => {
                amount(*times) * appraise(g, effects, seat, this, picked)
            }
            Effect::If {
                have,
                at_least,
                then,
                otherwise,
            } => {
                let met = g.amount(*have, seat, this) >= *at_least;
                appraise(g, if met { then } else { otherwise }, seat, this, picked)
            }
        };
    }
    total
}

impl Duel {
    fn instinct_for(&self, action: Action, reach: i16) -> f32 {
        let seat = self.side;
        let me = self.player(seat);
        match action {
            Action::Keep(mask) => me
                .hand
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let keep = mask & (1 << i) != 0;
                    let cheap = 1.6 - 0.7 * f32::from(self.lib[c.def].cost);
                    if keep { cheap } else { 0. }
                })
                .sum(),
            Action::End => 0.,
            Action::Pick(i) => match &self.offer {
                Offer::None => 0.,
                Offer::Cards(cards, _) => {
                    let gap =
                        f32::from(self.lib[cards[usize::from(i)]].cost) - f32::from(me.crystals);
                    -0.3 * gap.abs()
                }
                Offer::Modes(modes, task) => {
                    let effects = &modes[usize::from(i)].effects;
                    0.4 * appraise(self, effects, seat, 0, task.picked)
                }
            },
            Action::Power(target) => {
                let def = &self.lib[me.power];
                0.6 * appraise(self, &def.play, seat, 0, target) + 0.3
            }
            Action::Play(i, target) => {
                let id = me.hand[usize::from(i)].def;
                let def = &self.lib[id];
                let effect = appraise(self, &def.play, seat, 0, target);
                match def.kind {
                    // Bodies are nearly always worth their mana.
                    Kind::Unit => 1.2 + 0.35 * f32::from(def.cost) + 0.45 * effect,
                    _ if id == self.lib.coin => {
                        let next = me.mana + 1;
                        let unlocks = me.hand.iter().any(|c| self.cost(seat, c.def) == next);
                        if unlocks { 1. } else { -2. }
                    }
                    _ => 0.55 * effect - 0.4 * f32::from(def.cost),
                }
            }
            Action::Attack(uid, to) => {
                let (_, slot) = self.find(uid).expect("a legal attacker is in play");
                let attack = self.power(seat, slot);
                let unit = &me.board[slot];
                let foe = self.player(1 - seat);
                match to {
                    Who::Hero(_) => {
                        if reach >= foe.effective() {
                            return 12.;
                        }
                        let life = f32::from(foe.effective().max(1));
                        1.0 + f32::from(attack) * (0.12 + 2. / life)
                    }
                    Who::Unit(target) => {
                        let (s, i) = self.find(target).expect("a legal target is in play");
                        let t = &foe.board[i];
                        let reply = self.power(s, i);
                        let kills = !t.keys.contains(Keys::SHELL)
                            && (attack >= t.health || unit.keys.contains(Keys::VENOM));
                        let dies = !unit.keys.contains(Keys::SHELL)
                            && (reply >= unit.health
                                || (reply > 0 && t.keys.contains(Keys::VENOM)));
                        let gain = if kills {
                            worth(self, s, i) + 1.
                        } else {
                            0.4 * f32::from(attack.min(t.health))
                        };
                        let loss = if dies {
                            worth(self, seat, slot)
                        } else {
                            0.35 * f32::from(reply.min(unit.health))
                        };
                        let wall = f32::from(u8::from(t.keys.contains(Keys::GUARD)));
                        0.5 * (gain - loss) + 0.5 * wall + 0.4
                    }
                }
            }
        }
    }
}

impl search::Game for Duel {
    type Action = Action;

    fn actor(&self) -> Option<usize> {
        self.actor().map(usize::from)
    }
    fn actions(&self, out: &mut Vec<Action>) {
        self.actions(out);
    }
    fn apply(&mut self, action: Action) {
        self.apply(action, &mut ());
    }

    // Name cards and board slots rather than instances. Two copies of a card
    // are the same idea, and unit numbers can differ between deals.
    fn key(&self, action: Action) -> u64 {
        let place = |who: Option<Who>| match who {
            None => 0,
            Some(Who::Hero(s)) => 1 + u64::from(s),
            Some(Who::Unit(uid)) => self.find(uid).map_or(3, |(s, slot)| {
                let def = self.player(s).board[slot].def.0;
                8 + (u64::from(def) << 8) + (u64::from(s) << 4) + slot as u64
            }),
        };
        let me = self.player(self.side);
        let (kind, what, target) = match action {
            Action::Keep(mask) => {
                // Which cards stay, whatever order they were dealt in.
                let mut kept: Vec<_> = (0..me.hand.len())
                    .filter(|i| mask & (1 << i) != 0)
                    .map(|i| u64::from(me.hand[i].def.0))
                    .collect();
                kept.sort_unstable();
                (1, kept.iter().fold(0, |sum, id| sum * 257 + id + 1), 0)
            }
            Action::Play(i, to) => (2, me.hand[usize::from(i)].def.0.into(), place(to)),
            Action::Attack(uid, to) => (3, place(Some(Who::Unit(uid))), place(Some(to))),
            Action::Power(to) => (4, 0, place(to)),
            Action::Pick(i) => match &self.offer {
                Offer::Cards(cards, _) => (5, cards[usize::from(i)].0.into(), 0),
                _ => (6, i.into(), 0),
            },
            Action::End => (7, 0, 0),
        };
        kind | (what << 3) | (target << 36)
    }

    fn redeal(&mut self, seat: usize, rng: &mut StdRng) {
        let lib = self.lib;
        for (s, p) in self.players.iter_mut().enumerate() {
            // Both lists are public knowledge. Where each card went is not.
            let hidden = |c: &Card| s != seat && c.origin == Origin::Deck;
            let mut cards: List<CardId, { cards::DECK + HAND }> = List::default();
            for &id in p.deck.iter() {
                cards.push(id);
            }
            for card in p.hand.iter().filter(|c| hidden(c)) {
                cards.push(card.def);
            }
            // Forget the true order before shuffling.
            cards.sort_unstable();
            cards.shuffle(rng);
            for card in p.hand.iter_mut() {
                if hidden(card) {
                    card.def = cards.pop().expect("a card for every place");
                } else if let Origin::Found(pool) = card.origin
                    && s != seat
                {
                    let pool = &lib.pools[usize::from(pool)];
                    card.def = pool[rng.random_range(0..pool.len())];
                }
            }
            p.deck.clear();
            for &id in cards.iter() {
                p.deck.push(id);
            }
        }
        self.dice = Dice(rng.random());
    }

    fn instinct(&self, actions: &[Action], out: &mut Vec<f32>) {
        // Everything that could hit the hero right now, to notice a win.
        let reach = actions
            .iter()
            .map(|a| match *a {
                Action::Attack(uid, Who::Hero(_)) => {
                    self.find(uid).map_or(0, |(s, slot)| self.power(s, slot))
                }
                _ => 0,
            })
            .sum();
        out.extend(actions.iter().map(|&a| self.instinct_for(a, reach)));
    }

    fn clock(&self) -> u32 {
        self.turn.into()
    }

    fn scores(&self, out: &mut Vec<f32>) {
        let first = match self.outcome {
            Outcome::Open => estimate(self, &WEIGHTS),
            Outcome::Draw => 0.5,
            Outcome::Won(seat) => f32::from(1 - seat),
        };
        out.extend([first, 1. - first]);
    }
}

/// Think for a number of iterations and return the most trusted action.
pub fn choose(g: &Duel, iterations: usize, seed: u64, settings: Settings) -> Option<Action> {
    let mut search = Search::new(*g, usize::from(g.actor()?), seed, settings);
    search.run(iterations);
    search.best()
}
