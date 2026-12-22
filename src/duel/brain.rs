//! How the computer plays. Quick rules of thumb order the moves, a weighted
//! sum estimates who is ahead, and `search` does the actual thinking.
use super::{cards::*, *};
use crate::search;
use rand::{
    Rng,
    rngs::StdRng,
    seq::{IndexedRandom, SliceRandom},
};

/// Estimated advantage in log-odds per unit of each feature in `measure`.
/// Fitted to self-play results by `deckapod duel tune`. The last seven are for
/// things that Low Tide does not have.
pub(super) const WEIGHTS: [f32; FEATURES] = [
    0.0649, -0.0918, 0.0447, 0.0698, -0.2675, 0.0651, 0.0497, 0.4159, -0.0013, 0.2842, 0.6183,
    0.1358, -0.146, 0.0646, 0.7708, -0.03, 0.06, 0.4, -0.04, -0.1, 0.1, 0.03, 0.1,
];
/// The same for real cards, from 2,400 matches between the classic decks.
pub(super) const REAL: [f32; FEATURES] = [
    0.095, 1.005, 0.113, 0.088, 0.214, -0.004, 0.111, 0.416, -0.001, 0.384, 0.723, 0.092, -0.073,
    0.435, -0.285, -0.747, 0.102, 0.804, -0.014, -0.12, -0.224, -0.018, -0.11,
];
pub const FEATURES: usize = 23;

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
        let keys = u.abilities();
        if !keys.contains(Keys::ROOTED) {
            f[2] += attack;
        }
        f[3] += health;
        f[4] += 1.;
        if keys.contains(Keys::GUARD) {
            f[5] += health;
        }
        if keys.contains(Keys::SHELL) {
            f[6] += attack + 1.;
        }
        f[7] += flag(keys.contains(Keys::VENOM));
        if keys.contains(Keys::DRAIN) {
            f[8] += attack;
        }
        if !u.silent {
            f[11] += flag(!def.on.is_empty() || !def.aura.is_empty());
            f[13] += flag(!def.death.is_empty() || keys.contains(Keys::REGROW));
        }
        if u.frozen {
            f[18] += attack;
        }
        if keys.intersects(Keys::STEALTH | Keys::ELUSIVE) {
            f[21] += attack;
        }
        if keys.contains(Keys::FLURRY) {
            f[22] += attack;
        }
    }
    f[16] = heft(p);
    f[17] = p.secrets.len() as f32;
    f[19] = f32::from(p.owed);
    f[20] = f32::from(p.focus);
    f[9] = p.hand.len() as f32;
    f[10] = f32::from(p.crystals);
    f[12] = flag(g.side == seat);
    // How much of the enemy's remaining life this board threatens per turn.
    let rival = f32::from(g.player(1 - seat).effective().max(1));
    let threat = f[2] + f32::from(if p.armed() { p.weapon.attack } else { 0 });
    f[14] = (threat / rival).min(1.5);
    f[15] = flag(threat >= rival);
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
pub(super) fn worth(g: &Duel, seat: u8, slot: usize) -> f32 {
    let u = &g.player(seat).board[slot];
    let def = &g.lib[u.def];
    let extra = !u.silent && (!def.on.is_empty() || !def.aura.is_empty());
    f32::from(g.power(seat, slot))
        + 0.7 * f32::from(u.health)
        + 1.5 * f32::from(u8::from(extra))
        + 1.5 * f32::from(u8::from(u.has(Keys::SHELL | Keys::VENOM)))
}

/// Attack that every point of a weapon's durability still promises.
fn heft(p: &Player) -> f32 {
    f32::from(p.weapon.attack.max(0)) * f32::from(p.weapon.durability.clamp(0, 4))
}

fn flag(b: bool) -> f32 {
    f32::from(u8::from(b))
}

/// What a list of effects does for the acting side, judged before it happens.
struct Appraiser<'a> {
    g: &'a Duel,
    ctx: Ctx,
    /// Extra damage if this is a spell.
    focus: i16,
    spell: bool,
}

impl Appraiser<'_> {
    fn new(g: &Duel, seat: u8, picked: Option<Who>, spell: bool) -> Appraiser<'_> {
        Appraiser {
            g,
            ctx: Ctx {
                seat,
                this: 0,
                picked,
            },
            focus: if spell { g.player(seat).focus } else { 0 },
            spell,
        }
    }

    fn unit(&self, who: Who) -> Option<(u8, usize)> {
        match who {
            Who::Unit(uid) => self.g.find(uid),
            Who::Hero(_) => None,
        }
    }
    /// Positive for the other side's things, since losing them helps.
    fn foe(&self, seat: u8) -> f32 {
        if seat == self.ctx.seat { -1. } else { 1. }
    }
    fn lose(&self, who: Who) -> f32 {
        self.unit(who)
            .map_or(0., |(s, i)| self.foe(s) * worth(self.g, s, i))
    }

    fn hit(&self, who: Who, n: f32) -> f32 {
        let g = self.g;
        match who {
            Who::Hero(s) => {
                let life = f32::from(g.player(s).effective());
                if g.player(s).immune {
                    0.
                } else if n >= life {
                    self.foe(s) * 100.
                } else {
                    self.foe(s) * n * (0.35 + 3. / life.max(4.))
                }
            }
            Who::Unit(uid) => g.find(uid).map_or(0., |(s, i)| {
                let u = &g.player(s).board[i];
                self.foe(s)
                    * if u.has(Keys::IMMUNE) || n <= 0. {
                        0.
                    } else if u.has(Keys::SHELL) {
                        1.5
                    } else if n >= f32::from(u.health) {
                        // Removing exactly enough is better than wasting damage.
                        worth(g, s, i) + 1. - 0.3 * (n - f32::from(u.health)).min(5.)
                    } else {
                        0.5 * n
                    }
            }),
        }
    }

    /// The value of doing something to everything a target names. `own` stands
    /// for the unit being played, which is not on the board yet.
    fn over(&self, to: Target, own: f32, value: &dyn Fn(Who) -> f32) -> f32 {
        let all = |f: Filter| {
            self.g
                .everyone(self.ctx.seat)
                .filter(move |&w| self.g.fits(f, self.ctx, w))
        };
        let average = |f: Filter, n: f32| {
            let (count, sum) = all(f).fold((0., 0.), |(n, sum), w| (n + 1., sum + value(w)));
            if count > 0. {
                sum * f32::min(n / count, 1.)
            } else {
                0.
            }
        };
        match to {
            Target::Picked => self.ctx.picked.map_or(0., value),
            Target::Hero => value(Who::Hero(self.ctx.seat)),
            Target::EnemyHero => value(Who::Hero(1 - self.ctx.seat)),
            Target::All(f) => all(f).map(value).sum(),
            Target::Random(f) => average(f, 1.),
            Target::Few(n, f) => average(f, n.into()),
            Target::Spare(f) => average(f, 1.).mul_add(-1., all(f).map(value).sum()),
            Target::Beside => {
                let Some((s, i)) = self.ctx.picked.and_then(|w| self.unit(w)) else {
                    return 0.;
                };
                let board = &self.g.player(s).board;
                [i.wrapping_sub(1), i + 1]
                    .into_iter()
                    .filter_map(|i| board.get(i))
                    .map(|u| value(Who::Unit(u.uid)))
                    .sum()
            }
            Target::Neighbors => own * self.g.player(self.ctx.seat).board.len().min(2) as f32,
            Target::This | Target::It | Target::Newest => own,
        }
    }

    fn all(&self, effects: &[Effect]) -> f32 {
        let (g, seat) = (self.g, self.ctx.seat);
        let (me, room) = (g.player(seat), HAND - g.player(seat).hand.len().min(HAND));
        let space = BOARD - me.board.len();
        let amount = |n: Amount| f32::from(g.amount(n, self.ctx));
        let body = |id: CardId| {
            let def = &g.lib[id];
            f32::from(def.attack) + 0.7 * f32::from(def.health)
        };
        let mut total = 0.;
        // Whether something earlier in the list has already killed the target.
        let mut dead = false;
        for e in effects {
            total += match e {
                Effect::Damage { n, to } => {
                    let n = amount(*n) + f32::from(self.focus);
                    if *to == Target::Picked
                        && let Some((s, i)) = self.ctx.picked.and_then(|w| self.unit(w))
                    {
                        let u = &g.player(s).board[i];
                        dead |= n >= f32::from(u.health) && !u.has(Keys::SHELL | Keys::IMMUNE);
                    }
                    self.over(*to, -0.5 * n, &|w| self.hit(w, n))
                }
                Effect::Split { n, among } => {
                    let n = amount(*n) + f32::from(self.focus);
                    n * self.over(Target::Random(*among), 0., &|w| self.hit(w, 1.))
                }
                Effect::Heal { n, to } => {
                    let n = amount(*n);
                    self.over(*to, 0., &|w| {
                        let missing = match (self.unit(w), w) {
                            (Some((s, i)), _) => {
                                let u = &g.player(s).board[i];
                                -self.foe(s) * f32::from(u.max - u.health)
                            }
                            (None, Who::Hero(s)) => {
                                -self.foe(s) * f32::from(HEALTH - g.player(s).health)
                            }
                            _ => 0.,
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
                    let each = (amount(*attack) + amount(*health))
                        * if *fleeting { 0.5 } else { 1. }
                        + keys.bits().count_ones() as f32;
                    self.over(*to, each, &|w| match w {
                        Who::Hero(s) => -self.foe(s) * 0.4 * amount(*attack),
                        Who::Unit(_) => self.unit(w).map_or(0., |(s, _)| -self.foe(s) * each),
                    })
                }
                Effect::Set { attack, health, to } => self.over(*to, 0., &|w| {
                    if let (Who::Hero(s), Some(n)) = (w, health) {
                        let change = amount(*n) - f32::from(g.player(s).health);
                        return -0.4 * self.foe(s) * change;
                    }
                    self.unit(w).map_or(0., |(s, i)| {
                        let u = &g.player(s).board[i];
                        let ctx = Ctx {
                            picked: Some(w),
                            ..self.ctx
                        };
                        let change = |n: Option<Amount>, now: i16| {
                            n.map_or(0., |n| f32::from(g.amount(n, ctx) - now))
                        };
                        -self.foe(s)
                            * (change(*attack, g.power(s, i)) + 0.7 * change(*health, u.health))
                    })
                }),
                Effect::Swap(to) => self.over(*to, 0., &|w| {
                    self.unit(w).map_or(0., |(s, i)| {
                        let (a, h) = (g.power(s, i), g.player(s).board[i].health);
                        if a <= 0 {
                            self.lose(w)
                        } else {
                            -self.foe(s) * 0.3 * f32::from(h - a)
                        }
                    })
                }),
                Effect::Strip { keys, to } => self.over(*to, 0., &|w| {
                    self.unit(w).map_or(0., |(s, i)| {
                        let held = g.player(s).board[i].abilities() & *keys;
                        self.foe(s) * 1.5 * held.bits().count_ones() as f32
                    })
                }),
                Effect::Destroy(to) => self.over(*to, -3., &|w| self.lose(w)),
                Effect::Return { to, .. } => self.over(*to, -1., &|w| 0.6 * self.lose(w)),
                Effect::Freeze(to) => self.over(*to, 0., &|w| match (self.unit(w), w) {
                    (Some((s, i)), _) => self.foe(s) * 0.5 * f32::from(g.power(s, i)),
                    (None, Who::Hero(s)) => self.foe(s) * 0.2 * heft(g.player(s)).min(5.),
                    _ => 0.,
                }),
                Effect::Silence(to) => self.over(*to, 0., &|w| {
                    self.unit(w).map_or(0., |(s, i)| {
                        let u = &g.player(s).board[i];
                        let def = &g.lib[u.def];
                        let gained = f32::from((u.attack - def.attack + u.max - def.health).max(0));
                        let text = u.keys.bits().count_ones() as f32
                            + flag(
                                !def.on.is_empty() || !def.death.is_empty() || !def.aura.is_empty(),
                            );
                        self.foe(s) * if u.silent { 0. } else { gained + 1.5 * text }
                    })
                }),
                Effect::Steal { to, fleeting } => self.over(*to, 0., &|w| {
                    self.unit(w).map_or(0., |(s, i)| {
                        let swing = if *fleeting {
                            f32::from(g.power(s, i))
                        } else {
                            1.8 * worth(g, s, i)
                        };
                        self.foe(s).max(0.) * swing
                    })
                }),
                Effect::Transform { to, card } => self.over(*to, 0., &|w| {
                    self.unit(w)
                        .map_or(0., |(s, i)| self.foe(s) * (worth(g, s, i) - body(card.id)))
                }),
                Effect::Mimic(to) => self.over(*to, 0., &|w| self.lose(w).abs()),
                Effect::Revive { .. } => 2.,
                Effect::Attach { to, card } => {
                    // Extra text is a gift, unless it is there to kill.
                    let charm = &g.lib[card.id];
                    let curse = (charm.on.iter().flat_map(|t| &t.effects))
                        .any(|e| matches!(e, Effect::Destroy(Target::This)));
                    self.over(*to, 1.5, &|w| {
                        if curse {
                            0.8 * self.lose(w)
                        } else {
                            self.unit(w).map_or(0., |(s, _)| -1.5 * self.foe(s))
                        }
                    })
                }
                Effect::Draw(n) => 2.2 * amount(*n).min(room.min(me.deck.len()) as f32),
                Effect::Fetch { n, .. } => 2.4 * amount(*n).min(room.min(me.deck.len()) as f32),
                Effect::Discard(n) => -1.8 * amount(*n).min(me.hand.len().saturating_sub(1) as f32),
                Effect::Copy { of, hand } => {
                    if *hand {
                        self.over(*of, 2., &|_| 2.)
                    } else if space == 0 {
                        0.
                    } else {
                        self.over(*of, 3., &|w| self.lose(w).abs())
                    }
                }
                Effect::Conjure { n, hand, .. } => {
                    let n = amount(*n);
                    if *hand {
                        2. * n.min(room as f32)
                    } else {
                        5. * n.min(space as f32)
                    }
                }
                Effect::Spy { n, .. } => 2. * amount(*n).min(room as f32),
                Effect::Equip(card) => {
                    let def = &g.lib[card.id];
                    0.8 * f32::from(def.attack) * f32::from(def.health) - 0.6 * heft(me)
                }
                Effect::Sharpen { attack, durability } if me.armed() => {
                    0.6 * amount(*attack) * f32::from(me.weapon.durability)
                        + 0.5 * amount(*durability) * f32::from(me.weapon.attack)
                }
                Effect::Disarm => -0.6 * heft(me),
                Effect::Expose => -1.5 * me.secrets.len() as f32,
                Effect::Promise { less, kind, .. } => {
                    let use_for = me.hand.iter().any(|c| g.lib[c.def].kind == *kind);
                    if use_for { 0.5 * f32::from(*less) } else { -1. }
                }
                Effect::Inherit(_) => 3.,
                Effect::Rally(cards) => {
                    let sum: f32 = cards.iter().map(|c| 0.5 + body(c.id)).sum();
                    sum / cards.len() as f32 * space.min(1) as f32
                }
                Effect::Lottery(effects) => self.all(effects) / effects.len() as f32,
                Effect::Rival(effects) => {
                    let mut turned = Appraiser::new(g, 1 - seat, self.ctx.picked, self.spell);
                    turned.focus = 0;
                    -turned.all(effects)
                }
                Effect::Summon { card, n } => amount(*n).min(space as f32) * body(card.id),
                Effect::Gain { n, .. } => 1.5 * amount(*n).min(room as f32),
                Effect::Discover(_) | Effect::Dig(_) => 2.2,
                Effect::Crystal(n) => 2.5 * f32::from(*n),
                Effect::Mana(_) => 0.2,
                Effect::Choose(modes) => {
                    modes.iter().map(|m| self.mode(m)).fold(f32::MIN, f32::max)
                }
                Effect::Repeat { times, effects } => amount(*times) * self.all(effects),
                Effect::If {
                    have,
                    at_least,
                    then,
                    otherwise,
                } => {
                    let have = match have {
                        Amount::Of(Measure::PickedDead) => i16::from(dead),
                        n => g.amount(*n, self.ctx),
                    };
                    self.all(if have >= *at_least { then } else { otherwise })
                }
                Effect::Sharpen { .. }
                | Effect::Redirect(_)
                | Effect::Strike
                | Effect::Spring(_) => 0.,
            };
        }
        total
    }

    /// The best a mode can do, wherever it is aimed.
    fn mode(&self, m: &Mode) -> f32 {
        let Some(aim) = m.aim else {
            return self.all(&m.effects);
        };
        self.g
            .aims(self.ctx.seat, aim, self.spell)
            .map(|who| Appraiser::new(self.g, self.ctx.seat, Some(who), self.spell).all(&m.effects))
            .reduce(f32::max)
            .unwrap_or(0.)
    }
}

impl Duel {
    /// `ahead` is this position with one more card counted as played.
    fn instinct_for(&self, ahead: &Duel, action: Action, reach: i16) -> f32 {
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
                Offer::Cards(cards, _) | Offer::Deck(cards) => {
                    let gap =
                        f32::from(self.lib[cards[usize::from(i)]].cost) - f32::from(me.crystals);
                    -0.3 * gap.abs()
                }
                Offer::Modes(modes, task) => {
                    let judge = Appraiser::new(self, seat, task.picked, task.spell);
                    0.4 * judge.mode(&modes[usize::from(i)])
                }
                Offer::Aims(aims, effects, task) => {
                    let picked = Some(aims[usize::from(i)]);
                    0.6 * Appraiser::new(self, seat, picked, task.spell).all(effects)
                }
            },
            Action::Power(target) => {
                let def = &self.lib[me.power];
                0.6 * Appraiser::new(self, seat, target, false).all(&def.play) + 0.3
            }
            Action::Play(i, target, at) => {
                let card = &me.hand[usize::from(i)];
                let def = &self.lib[card.def];
                if let [Effect::Mana(n)] = def.play[..] {
                    // Worth it only if something becomes affordable.
                    let next = me.mana - self.price(seat, card) + n;
                    let unlocks = me.hand.iter().any(|c| {
                        let cost = self.price(seat, c);
                        cost > me.mana && cost <= next
                    });
                    return if unlocks { 1. } else { -2. };
                }
                let spell = def.kind == Kind::Spell;
                let effect = Appraiser::new(ahead, seat, target, spell).all(&def.play);
                let cost = f32::from(def.cost) + f32::from(def.overload);
                match def.kind {
                    // Bodies are nearly always worth their mana.
                    Kind::Unit => {
                        let at = usize::from(at);
                        let friends = me.board.len().min(at + 1) - at.saturating_sub(1);
                        1.2 + 0.35 * cost + 0.45 * effect + 0.3 * friends as f32 * flag(def.nearby)
                    }
                    Kind::Weapon => 1. + 0.35 * cost + 0.45 * effect - 0.4 * heft(me),
                    _ if def.trap.is_some() => 1. + 0.3 * cost,
                    _ => 0.55 * effect - 0.4 * cost,
                }
            }
            Action::Attack(from, to) => {
                let attack = self.might(from);
                let foe = self.player(1 - seat);
                // A swing uses up some of the weapon.
                let wear = match from {
                    Who::Hero(_) if me.armed() => 0.3 * f32::from(me.weapon.attack),
                    _ => 0.,
                };
                match to {
                    Who::Hero(_) => {
                        if reach >= foe.effective() {
                            return 12.;
                        }
                        let life = f32::from(foe.effective().max(1));
                        1.0 + f32::from(attack) * (0.12 + 2. / life) - 0.3 * wear
                    }
                    Who::Unit(target) => {
                        let (s, i) = self.find(target).expect("a legal target is in play");
                        let t = &foe.board[i];
                        let reply = self.power(s, i);
                        let (venom, loss) = match from {
                            Who::Hero(_) => {
                                let judge = Appraiser::new(self, 1 - seat, None, false);
                                let hurt = judge.hit(from, f32::from(reply));
                                (false, 0.7 * hurt + wear)
                            }
                            Who::Unit(uid) => {
                                let (_, slot) = self.find(uid).expect("a legal attacker");
                                let unit = &me.board[slot];
                                let dies = !unit.has(Keys::SHELL | Keys::IMMUNE)
                                    && (reply >= unit.health || (reply > 0 && t.has(Keys::VENOM)));
                                let loss = if dies {
                                    worth(self, seat, slot)
                                } else {
                                    0.35 * f32::from(reply.min(unit.health))
                                };
                                (unit.has(Keys::VENOM), loss)
                            }
                        };
                        let kills = !t.has(Keys::SHELL) && (attack >= t.health || venom);
                        let gain = if kills {
                            worth(self, s, i) + 1.
                        } else {
                            0.4 * f32::from(attack.min(t.health))
                        };
                        0.5 * (gain - loss) + 0.5 * flag(t.has(Keys::GUARD)) + 0.4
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
            Action::Play(i, to, at) => {
                let card = u64::from(me.hand[usize::from(i)].def.0);
                (2, card | (u64::from(at) << 16), place(to))
            }
            Action::Attack(from, to) => (3, place(Some(from)), place(Some(to))),
            Action::Power(to) => (4, 0, place(to)),
            Action::Pick(i) => match &self.offer {
                Offer::Cards(cards, _) | Offer::Deck(cards) => {
                    (5, cards[usize::from(i)].0.into(), 0)
                }
                Offer::Aims(aims, ..) => (6, 8, place(Some(aims[usize::from(i)]))),
                _ => (6, i.into(), 0),
            },
            Action::End => (7, 0, 0),
        };
        kind | (what << 3) | (target << 36)
    }

    fn redeal(&mut self, seat: usize, rng: &mut StdRng) {
        let lib = self.lib;
        for s in [0, 1] {
            // Both lists are public knowledge. Where each card went is not.
            let hidden = |c: &Card| s != seat && c.origin == Origin::Deck;
            let p = &self.players[s];
            let mut cards: List<CardId, { DECK + HAND + SECRETS }> = List::default();
            for &id in p.deck.iter() {
                cards.push(id);
            }
            for card in p.hand.iter().chain(p.secrets.iter()).filter(|c| hidden(c)) {
                cards.push(card.def);
            }
            // Forget the true order before shuffling.
            cards.sort_unstable();
            cards.shuffle(rng);
            for i in 0..p.secrets.len() {
                let card = self.players[s].secrets[i];
                // Only a secret can be where a secret is, and never two alike.
                let fits = |id: CardId, g: &Self| {
                    lib[id].trap.is_some() && g.players[s].secrets[..i].iter().all(|c| c.def != id)
                };
                if hidden(&card) {
                    let at = cards.iter().position(|&id| fits(id, self));
                    let at = at.expect("the real one is still among them");
                    self.players[s].secrets[i].def = cards.remove(at);
                } else if s != seat
                    && let Origin::Found(pool) = card.origin
                    && let Some(id) = self.candidate(pool, s as u8, &[], rng)
                    && fits(id, self)
                {
                    self.players[s].secrets[i].def = id;
                }
            }
            for i in 0..self.players[s].hand.len() {
                let card = self.players[s].hand[i];
                let new = match card.origin {
                    _ if hidden(&card) => cards.pop(),
                    _ if s == seat => None,
                    Origin::Found(pool) => self.candidate(pool, s as u8, &[], rng),
                    // Copied from the reader, who knows their own deck.
                    Origin::Copied => self.players[1 - s].deck.choose(rng).copied(),
                    _ => None,
                };
                if let Some(id) = new {
                    self.players[s].hand[i].def = id;
                }
            }
            let deck = &mut self.players[s].deck;
            deck.clear();
            for &id in cards.iter() {
                deck.push(id);
            }
        }
        self.dice = Dice(rng.random());
    }

    fn instinct(&self, actions: &[Action], out: &mut Vec<f32>) {
        // Everything that could hit the hero right now, to notice a win.
        let reach = actions
            .iter()
            .map(|a| match *a {
                Action::Attack(from, Who::Hero(_)) => self.might(from),
                _ => 0,
            })
            .sum();
        let mut ahead = *self;
        let me = ahead.player_mut(self.side);
        (me.played, me.spells) = (me.played + 1, me.spells + 1);
        let taste = self.tastes[usize::from(self.side)];
        let tempts = |&a: &Action| self.instinct_for(&ahead, a, reach) + taste.urge(self, a);
        out.extend(actions.iter().map(tempts));
    }

    fn clock(&self) -> u32 {
        self.turn.into()
    }

    fn scores(&self, out: &mut Vec<f32>) {
        let first = match self.outcome {
            Outcome::Open => estimate(self, &self.lib.weights),
            Outcome::Draw => 0.5,
            Outcome::Won(seat) => f32::from(1 - seat),
        };
        out.extend([first, 1. - first]);
    }
}
