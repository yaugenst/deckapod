//! How the computer plays. Quick rules of thumb order the moves, a weighted
//! sum estimates who is ahead, and `search` does the actual thinking.
use super::{cards::*, *};
use crate::search;
use rand::{Rng, rngs::StdRng, seq::SliceRandom};

pub const FEATURES: usize = 18;
/// Estimated advantage in log-odds per unit of each feature in `measure`.
/// Fitted to self-play by `deckapod riptide tune`.
pub(super) const WEIGHTS: [f32; FEATURES] = [
    0.05, 0.15, 0.12, 0.08, 0.15, 0.1, 0.3, 0.05, 0.35, 0.25, 0.1, 0.5, 0.6, 0.2, 0.05, 0.03, 0.1,
    0.3,
];

fn flag(b: bool) -> f32 {
    f32::from(u8::from(b))
}

/// One side's features. The estimate uses the difference between the sides.
fn measure(g: &Riptide, seat: usize) -> [f32; FEATURES] {
    let me = &g.players[seat];
    let rival = f32::from(g.players[1 - seat].life.max(1));
    let mut f = [0.; FEATURES];
    let life = f32::from(me.life.max(0));
    (f[0], f[1]) = (life, life.min(12.).sqrt());
    for p in me.field.iter() {
        let def = g.card(p.def);
        if !p.creature() {
            f[17] += flag(p.host == 0);
            continue;
        }
        if p.held {
            continue;
        }
        let (power, toughness) = (f32::from(p.power().max(0)), f32::from(p.toughness()));
        f[2] += power;
        f[3] += toughness;
        f[4] += 1.;
        if p.has(Keys::FLYING | Keys::UNBLOCKABLE) {
            f[5] += power;
        }
        f[6] += flag(p.has(Keys::DEATHTOUCH)) + flag(p.has(Keys::FIRST_STRIKE));
        if p.has(Keys::LIFELINK) {
            f[7] += power;
        }
        f[13] += flag(def.abilities.iter().any(|a| a.when != When::Enters));
        f[14] += flag(!p.tapped);
    }
    f[8] = me.hand.len() as f32;
    f[9] = f32::from(me.land().min(7));
    f[10] = flag(usize::from(g.side) == seat);
    f[11] = (f[5] / rival).min(1.);
    f[12] = (f[2] / rival).min(1.5);
    let quick = me.hand.iter().filter(|c| g.card(c.def).quick());
    f[15] = f32::from(me.mana().min(5)) * flag(quick.count() > 0);
    let able = |c: &&Card| {
        let def = g.card(c.def);
        def.kind != Kind::Land
            && me.land() >= def.cost.total()
            && g.split(&me.lands, &def.cost).is_some()
    };
    f[16] = me.hand.iter().filter(able).count() as f32;
    f
}

pub fn features(g: &Riptide) -> [f32; FEATURES] {
    let (a, b) = (measure(g, 0), measure(g, 1));
    std::array::from_fn(|i| a[i] - b[i])
}

/// Features that depend on which cards are in a hand, not only on how many.
pub(super) const HIDDEN: [usize; 2] = [15, 16];

/// The chance that the first seat wins, at a glance.
pub(super) fn judge(features: &[f32; FEATURES], weights: &[f32; FEATURES]) -> f32 {
    let sum: f32 = features.iter().zip(weights).map(|(x, w)| x * w).sum();
    1. / (1. + (-sum).exp())
}

/// What a creature is worth on the table, in rough stat points.
pub(super) fn worth(g: &Riptide, p: &Perm) -> f32 {
    let power = f32::from(p.power().max(0));
    let mut sum = 0.5 + power + 0.7 * f32::from(p.toughness().max(0));
    if p.has(Keys::FLYING | Keys::UNBLOCKABLE) {
        sum += 0.5 * power;
    }
    if p.has(Keys::LIFELINK) {
        sum += 0.4 * power;
    }
    sum += 2. * flag(p.has(Keys::DEATHTOUCH)) + flag(p.has(Keys::FIRST_STRIKE | Keys::HEXPROOF));
    let lasting = |a: &Ability| !matches!(a.when, When::Enters | When::Dies);
    sum += flag(g.card(p.def).abilities.iter().any(lasting));
    if p.held { 0.2 * sum } else { sum }
}
fn body(g: &Riptide, id: CardId) -> f32 {
    worth(g, &Perm::new(0, id, g.card(id)))
}

/// More than anything else could be worth.
const WINS: f32 = 60.;

impl Riptide {
    /// What effects do for `seat`, judged before they happen.
    fn gain(&self, effects: &[Effect], seat: usize, this: u16, aims: &Aims) -> f32 {
        effects
            .iter()
            .map(|e| self.gain_one(e, seat, this, aims))
            .sum()
    }
    fn gain_one(&self, effect: &Effect, seat: usize, this: u16, aims: &Aims) -> f32 {
        let me = &self.players[seat];
        let foe = &self.players[1 - seat];
        match effect.act {
            Act::Fight => {
                let [Some(Who::Card(a)), Some(Who::Card(b))] = *aims else {
                    return 0.;
                };
                let (Some((_, a)), Some((_, b))) = (self.find(a), self.find(b)) else {
                    return 0.;
                };
                return self.hit(seat, 1 - seat, b, a.power(), a.has(Keys::DEATHTOUCH))
                    + self.hit(seat, seat, a, b.power(), b.has(Keys::DEATHTOUCH));
            }
            Act::Fog => {
                let attacked = usize::from(self.side) != seat && self.step != Step::Attack;
                let incoming = self.incoming();
                return if !attacked || incoming == 0 {
                    -4.
                } else if incoming >= me.life {
                    WINS
                } else {
                    0.4 * f32::from(incoming)
                };
            }
            _ => {}
        }
        let to = match effect.to {
            To::Aim => aims[0],
            To::Second => aims[1],
            To::This => Some(Who::Card(this)),
            To::You => Some(Who::Player(seat as u8)),
            To::Opponent => Some(Who::Player(1 - seat as u8)),
            To::All(filter) => {
                let mut sum = 0.;
                for (owner, player) in self.players.iter().enumerate() {
                    for p in player.field.iter() {
                        if self.fits(&filter, seat, this, owner, p) {
                            sum += self.gain_card(effect.act, seat, this, owner, p);
                        }
                    }
                }
                return sum;
            }
        };
        match to {
            Some(Who::Card(uid)) => self.find(uid).map_or(0., |(owner, p)| {
                self.gain_card(effect.act, seat, this, owner, p)
            }),
            Some(Who::Item(uid)) => {
                let Some(item) = self.stack.iter().find(|i| i.uid == uid) else {
                    return 0.;
                };
                let owner = usize::from(item.seat);
                let Act::Counter { unless } = effect.act else {
                    return 0.;
                };
                if owner == seat || unless > 0 && self.players[owner].mana() >= unless {
                    return -4.;
                }
                1. + self.promise(item)
            }
            Some(Who::Buried(def)) => 2. + 0.3 * f32::from(self.card(def).cost.total()),
            Some(Who::Player(p)) => {
                let mine = usize::from(p) == seat;
                let (sign, player) = if mine { (1., me) } else { (-1., foe) };
                let amount = |n: Amount| match n {
                    Amount::Fixed(n) => n,
                    Amount::Each { each } => self.count(&each, seat, this),
                };
                match effect.act {
                    Act::Damage { n } | Act::Lose { n } => {
                        let n = amount(n);
                        let fatal = if n >= player.life { WINS } else { 0. };
                        -sign
                            * (0.4 * f32::from(n) * (1. + 4. / f32::from(player.life.max(1)))
                                + fatal)
                    }
                    Act::Gain { n } => sign * 0.25 * f32::from(amount(n)),
                    Act::Draw { n } => {
                        let dry = usize::from(n) > player.deck.len();
                        sign * if dry { -WINS } else { 2. * f32::from(n) }
                    }
                    Act::Discard { n } => -sign * 1.6 * f32::from(n).min(player.hand.len() as f32),
                    Act::Token { card, n } => sign * f32::from(n) * body(self, card.id),
                    Act::Scry { n } => sign * 0.6 * f32::from(n),
                    Act::Settle => sign * if player.land() < 6 { 3. } else { 0.5 },
                    Act::Sacrifice => {
                        let all = player.creatures().map(|p| worth(self, p));
                        -sign * all.reduce(f32::min).unwrap_or(-1.)
                    }
                    _ => 0.,
                }
            }
            None => 0.,
        }
    }
    /// Damage to a creature, seen from `seat`.
    fn hit(&self, seat: usize, owner: usize, p: &Perm, n: i16, deadly: bool) -> f32 {
        let sign = if owner == seat { -1. } else { 1. };
        if n >= p.left() || deadly && n > 0 {
            sign * (1. + worth(self, p))
        } else {
            sign * 0.2 * f32::from(n)
        }
    }
    fn gain_card(&self, act: Act, seat: usize, this: u16, owner: usize, p: &Perm) -> f32 {
        // Positive for harm to the other side.
        let sign = if owner == seat { -1. } else { 1. };
        match act {
            Act::Damage { n } => {
                let n = match n {
                    Amount::Fixed(n) => n,
                    Amount::Each { each } => self.count(&each, seat, this),
                };
                self.hit(seat, owner, p, n, false)
            }
            Act::Destroy | Act::Exile => sign * (1. + worth(self, p)),
            Act::Bounce => {
                let def = self.card(p.def);
                let back = if def.token {
                    1.
                } else {
                    0.3 + 0.05 * f32::from(def.cost.total())
                };
                let saved = owner == seat && self.doomed(p);
                if saved {
                    2.
                } else {
                    sign * back * worth(self, p)
                }
            }
            Act::Grow { n } => -sign * 1.5 * f32::from(n),
            Act::Tap => {
                let useful = !p.tapped && usize::from(self.side) == seat;
                sign * worth(self, p) * if useful { 0.4 } else { 0.1 }
            }
            Act::Freeze => sign * 0.45 * worth(self, p),
            Act::Pump {
                power,
                toughness,
                keys,
            } => {
                let boost = Boost {
                    power,
                    toughness,
                    keys,
                };
                self.pump(seat, owner, p, boost)
            }
            _ => 0.,
        }
    }

    /// Something on the stack is about to kill it.
    fn doomed(&self, p: &Perm) -> bool {
        self.stack.last().is_some_and(|item| {
            item.aims.contains(&Some(Who::Card(p.uid)))
                && self.effects(item).iter().any(|e| match e.act {
                    Act::Damage {
                        n: Amount::Fixed(n),
                    } => n >= p.left(),
                    Act::Destroy | Act::Exile => true,
                    Act::Pump { toughness, .. } => -toughness >= p.left(),
                    _ => false,
                })
        })
    }

    /// What a boost for this turn does right now: save a creature, win a fight
    /// or add damage. Outside of that it is wasted.
    fn pump(&self, seat: usize, owner: usize, p: &Perm, boost: Boost) -> f32 {
        let sign = if owner == seat { 1. } else { -1. };
        if p.left() + boost.toughness <= 0 {
            return -sign * (1. + worth(self, p));
        }
        let mut after = *p;
        after.brief.power += boost.power;
        after.brief.toughness += boost.toughness;
        after.brief.keys |= boost.keys;
        if owner == seat
            && self.doomed(p)
            && (!self.doomed(&after) || boost.keys.contains(Keys::HEXPROOF))
        {
            return 1. + worth(self, p);
        }
        if self.step != Step::Clash || !(p.attacking || p.blocks != 0) {
            return -1.;
        }
        let attacker = if p.attacking {
            p
        } else if let Some((_, a)) = self.find(p.blocks) {
            a
        } else {
            return -1.;
        };
        let with = |x: &Perm| if x.uid == p.uid { after } else { *x };
        let change = self.skirmish(&with(attacker), &with) - self.skirmish(attacker, &|x| *x);
        if usize::from(self.side) == seat {
            change
        } else {
            -change
        }
    }

    /// What one attacker's fight brings its side, with blockers as they stand.
    fn skirmish(&self, a: &Perm, with: &impl Fn(&Perm) -> Perm) -> f32 {
        let foe = &self.players[usize::from(1 - self.side)];
        let face = |n: i16| {
            let life = foe.life.max(1);
            let rest = f32::from(self.incoming() - a.power());
            0.4 * f32::from(n) + WINS * flag(f32::from(n) + rest.max(0.) >= f32::from(life))
        };
        if !a.blocked {
            return face(a.power().max(0));
        }
        let (mut left, mut dealt, mut sum, mut deadly) = (a.power().max(0), 0, 0., false);
        for b in foe.field.iter().filter(|b| b.blocks == a.uid).map(with) {
            let need = if a.has(Keys::DEATHTOUCH) {
                1
            } else {
                b.left().max(0)
            };
            let falls = left >= need;
            if falls {
                sum += worth(self, &b);
                left -= need;
            }
            let silenced = falls && a.has(Keys::FIRST_STRIKE) && !b.has(Keys::FIRST_STRIKE);
            if !silenced && b.power() > 0 {
                dealt += b.power();
                deadly |= b.has(Keys::DEATHTOUCH);
            }
        }
        if a.has(Keys::TRAMPLE) {
            sum += face(left);
        }
        if dealt >= a.left() || deadly {
            sum -= worth(self, a);
        }
        sum
    }

    /// Damage to the defending player if nothing else happens.
    fn incoming(&self) -> i16 {
        let attackers = self.players[usize::from(self.side)].field.iter();
        let open = attackers.filter(|a| {
            let foes = &self.players[usize::from(1 - self.side)].field;
            a.attacking && !a.blocked && !foes.iter().any(|b| b.blocks == a.uid)
        });
        open.map(|a| a.power().max(0)).sum()
    }

    /// What something on the stack will bring whoever cast it.
    fn promise(&self, item: &Item) -> f32 {
        let def = self.card(item.def);
        let cost = 1.2 * f32::from(def.cost.total());
        let gain = match def.kind {
            Kind::Creature => body(self, item.def),
            Kind::Enchantment => 2. + self.lending(def, item.seat.into(), &item.aims),
            _ => self.gain(self.effects(item), item.seat.into(), item.this, &item.aims),
        };
        gain.max(cost)
    }
    /// What an enchantment does for its owner from now on.
    fn lending(&self, def: &Def, seat: usize, aims: &Aims) -> f32 {
        let Some(lend) = &def.lend else { return 0. };
        if let Some(Who::Card(uid)) = aims[0] {
            return self.find(uid).map_or(0., |(owner, p)| {
                let sign = if owner == seat { -1. } else { 1. };
                if lend.held {
                    sign * 0.8 * worth(self, p)
                } else {
                    -sign * f32::from(lend.power + lend.toughness)
                }
            });
        }
        let each = f32::from(lend.power + lend.toughness) * 0.7;
        each * (1. + self.players[seat].creatures().count() as f32)
    }

    fn instinct_for(&self, action: Action, seat: usize) -> f32 {
        let me = &self.players[seat];
        let foe = &self.players[1 - seat];
        match action {
            Action::Keep => {
                let lands = me
                    .hand
                    .iter()
                    .filter(|c| self.card(c.def).kind == Kind::Land);
                let gap = (lands.count() as f32 - 3.2).abs();
                4. - 2.2 * gap - 1.5 * f32::from(me.again)
            }
            Action::Again => 0.,
            Action::Land(i) => {
                let land = self.card(me.hand[usize::from(i)].def);
                let colors = land.color_mask();
                let mut sum = 5.;
                for card in me.hand.iter().map(|c| self.card(c.def)) {
                    for c in card.cost.colors().filter(|c| colors & 1 << c != 0) {
                        let have: u8 = (0..self.lib.lands.len())
                            .filter(|&l| self.lib.gives[l] & 1 << c != 0)
                            .map(|l| me.lands[l])
                            .sum();
                        sum += 0.6 * flag(have < card.cost.pips[c]);
                    }
                }
                let now = me.mana() + 1;
                let pressing = (me.hand.iter()).any(|c| {
                    let card = self.card(c.def);
                    card.kind != Kind::Land && card.cost.total() == now
                });
                sum + if !land.slow {
                    0.
                } else if pressing {
                    -1.
                } else {
                    1.
                }
            }
            Action::Cast(i, aims) => {
                let id = me.hand[usize::from(i)].def;
                let def = self.card(id);
                let cost = f32::from(def.cost.total());
                let calm = !self.asking;
                // A second main phase comes after the attack.
                let early =
                    calm && self.step == Step::Main && me.field.iter().any(Perm::may_attack);
                match def.kind {
                    Kind::Creature => {
                        let enters = def.abilities.iter().filter(|a| a.when == When::Enters);
                        let extra: f32 = enters
                            .filter(|a| a.aims.is_empty())
                            .map(|a| self.gain(&a.effects, seat, 0, &aims))
                            .sum();
                        let quick = def.keys.contains(Keys::FLASH);
                        let wait = early && !def.keys.contains(Keys::HASTE) && extra == 0.;
                        let base = 1. + 0.4 * cost + 0.3 * extra;
                        base - 1.6 * flag(calm && quick) - 0.8 * flag(wait)
                    }
                    Kind::Enchantment => 0.5 * self.lending(def, seat, &aims) - 0.2 * cost,
                    _ => {
                        let gain = self.gain(&def.effects, seat, 0, &aims);
                        let price = 1.5 + 0.3 * cost;
                        // What can be done later is better done later.
                        0.6 * (gain - price) - 0.5 * flag(calm && def.quick())
                    }
                }
            }
            Action::Use(uid, aims) => {
                let Some((_, p)) = self.find(uid) else {
                    return 0.;
                };
                let Some((_, ability)) = self.usable(seat, p) else {
                    return 0.;
                };
                let mut price = 0.1 + 0.15 * f32::from(ability.cost.total());
                if ability.sacrifice && !self.doomed(p) {
                    price += worth(self, p);
                }
                0.6 * (self.gain(&ability.effects, seat, uid, &aims) - price)
            }
            Action::Attack(uid) => {
                let Some((_, a)) = self.find(uid) else {
                    return 0.;
                };
                self.charge(a, me, foe)
            }
            Action::Block(uid, attacker) => {
                let (Some((_, b)), Some((_, a))) = (self.find(uid), self.find(attacker)) else {
                    return 0.;
                };
                let helpers = me.field.iter().filter(|p| p.blocks == attacker);
                let (mut hurt, mut n) = (b.power(), 0);
                for p in helpers {
                    hurt += p.power();
                    n += 1;
                }
                let stopped = if n == 0 { a.power() } else { 0 };
                let kills = hurt >= a.left() || b.has(Keys::DEATHTOUCH);
                let first = b.has(Keys::FIRST_STRIKE) && !a.has(Keys::FIRST_STRIKE) && kills;
                let dies = !first && (a.power() >= b.left() || a.has(Keys::DEATHTOUCH));
                let mut sum = 0.35 * f32::from(stopped);
                if kills {
                    sum += 0.5 + worth(self, a) * if n > 0 { 0.7 } else { 1. };
                }
                if dies {
                    sum -= worth(self, b);
                }
                let grave = self.incoming() >= me.life;
                0.6 * sum + if grave { 0.6 * f32::from(stopped) } else { 0. }
            }
            Action::Pick(i) => self.pick(i, seat),
            Action::Pass => {
                let grave = self.step == Step::Block && self.incoming() >= me.life;
                if grave { -4. } else { 0. }
            }
        }
    }

    /// Whether an attack is wise, given who could stand in the way.
    fn charge(&self, a: &Perm, me: &Player, foe: &Player) -> f32 {
        let power = f32::from(a.power());
        let life = f32::from(foe.life.max(1));
        let free = 0.35 * power + 3. * power / life;
        let mut worst = free;
        let mut guards = 0;
        for b in foe.field.iter().filter(|b| b.may_block(a)) {
            guards += 1;
            let falls = a.power() >= b.left() || a.has(Keys::DEATHTOUCH);
            let safe = falls && a.has(Keys::FIRST_STRIKE) && !b.has(Keys::FIRST_STRIKE);
            let dies = !safe && (b.power() >= a.left() || b.has(Keys::DEATHTOUCH));
            let mut sum = 0.;
            if falls {
                sum += worth(self, b);
            }
            if dies {
                sum -= worth(self, a);
            }
            worst = worst.min(sum);
        }
        // A crowd is harder to stop than one of them.
        let crowd = me
            .field
            .iter()
            .filter(|p| p.attacking || p.may_attack())
            .count();
        let share = if guards == 0 {
            0.
        } else {
            (guards as f32 / crowd.max(1) as f32).min(1.)
        };
        let mut sum = share * worst + (1. - share) * free;
        // Whoever attacks can't block next turn.
        if !a.has(Keys::VIGILANCE) {
            let back: i16 = foe.creatures().map(|p| p.power().max(0)).sum();
            sum -= 1.2 * (f32::from(back) / f32::from(me.life.max(1))).min(2.);
        }
        sum + 0.3
    }

    fn pick(&self, i: u8, seat: usize) -> f32 {
        let me = &self.players[seat];
        match self.choice {
            Choice::None => 0.,
            Choice::Discard(_) => {
                let card = self.card(me.hand[usize::from(i)].def);
                if card.kind == Kind::Land {
                    if me.land() >= 5 { 2. } else { -0.5 }
                } else {
                    let far = f32::from(card.cost.total()) - f32::from(me.land());
                    0.3 * far.max(0.) - 0.2 * f32::from(card.cost.total())
                }
            }
            Choice::Scry { kept, .. } => {
                let at = me.deck.len() - 1 - usize::from(kept);
                let card = self.card(me.deck[at]);
                let in_hand = me
                    .hand
                    .iter()
                    .filter(|c| self.card(c.def).kind == Kind::Land);
                let lands = f32::from(me.land()) + in_hand.count() as f32;
                let keep = if card.kind == Kind::Land {
                    1.5 * (4.5 - lands)
                } else {
                    0.8 * (lands - 2.5) - 0.3 * (f32::from(card.cost.total()) - lands).max(0.)
                };
                if i == 0 { keep.clamp(-2., 2.) } else { 0. }
            }
            Choice::Sacrifice => -worth(self, &me.field[usize::from(i)]),
            Choice::Aim(item) => {
                let mut options = List::default();
                self.options(&self.aims(&item)[0], seat, item.this, &mut options);
                let aims = [Some(options[usize::from(i)]), None];
                0.7 * self.gain(self.effects(&item), seat, item.this, &aims)
            }
        }
    }
}

impl search::Game for Riptide {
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

    // Name cards and places rather than instances, whose numbers can differ
    // between deals. The same move means something else in another step, and
    // when the other player makes it.
    fn key(&self, action: Action) -> u64 {
        let seat = usize::from(self.actor().unwrap_or_default());
        let me = &self.players[seat];
        let card = |uid: u16| {
            self.find(uid).map_or(0, |(s, p)| {
                let at = self.players[s].field.iter().position(|q| q.uid == uid);
                1 + s as u64 + 2 * at.unwrap_or_default() as u64 + 64 * u64::from(p.def.0)
            })
        };
        let place = |who: Option<Who>| match who {
            None => 0,
            Some(Who::Player(s)) => 1 + u64::from(s),
            Some(Who::Card(uid)) => 1 << 20 | card(uid),
            Some(Who::Item(uid)) => {
                let at = self.stack.iter().position(|i| i.uid == uid);
                2 << 20 | at.map_or(0, |i| 1 + i as u64 + 64 * u64::from(self.stack[i].def.0))
            }
            Some(Who::Buried(def)) => 3 << 20 | u64::from(def.0),
        };
        let held = |i: u8| {
            me.hand
                .get(usize::from(i))
                .map_or(0, |c| u64::from(c.def.0))
        };
        let (kind, what, a, b) = match action {
            Action::Keep => (1, 0, 0, 0),
            Action::Again => (2, 0, 0, 0),
            Action::Land(i) => (3, held(i), 0, 0),
            Action::Cast(i, [a, b]) => (4, held(i), place(a), place(b)),
            Action::Use(uid, [a, b]) => (5, card(uid), place(a), place(b)),
            Action::Attack(uid) => (6, card(uid), 0, 0),
            Action::Block(uid, attacker) => (7, card(uid), card(attacker), 0),
            Action::Pick(i) => {
                let what = match self.choice {
                    Choice::Discard(_) => held(i),
                    Choice::Sacrifice => card(me.field[usize::from(i)].uid),
                    _ => i.into(),
                };
                (8, what, 0, 0)
            }
            Action::Pass => (9, 0, 0, 0),
        };
        let when = self.step as u64 * 2 + seat as u64;
        [kind, what, a, b, when].iter().fold(0, |hash, part| {
            (hash ^ part)
                .wrapping_add(0x9e37_79b9_7f4a_7c15)
                .wrapping_mul(0xbf58_476d_1ce4_e5b9)
                .rotate_left(29)
        })
    }

    fn redeal(&mut self, seat: usize, rng: &mut StdRng) {
        // Both lists are public knowledge. Where each card went is not.
        let me = &mut self.players[seat];
        let (sunk, top) = (usize::from(me.sunk), usize::from(me.top));
        let end = me.deck.len().saturating_sub(top);
        if sunk < end {
            let unseen = &mut me.deck[sunk..end];
            unseen.sort_unstable();
            unseen.shuffle(rng);
        }
        let foe = &mut self.players[1 - seat];
        let mut cards: List<CardId, { DECK + HELD }> = List::default();
        for &id in foe.deck.iter() {
            cards.push(id);
        }
        for card in foe.hand.iter().filter(|c| !c.known) {
            cards.push(card.def);
        }
        // Forget the true order before shuffling.
        cards.sort_unstable();
        cards.shuffle(rng);
        for card in foe.hand.iter_mut().filter(|c| !c.known) {
            card.def = cards.pop().expect("a card for each that was taken");
        }
        for (slot, &id) in foe.deck.iter_mut().zip(cards.iter()) {
            *slot = id;
        }
        self.dice = Dice(rng.random());
    }

    fn instinct(&self, actions: &[Action], out: &mut Vec<f32>) {
        let seat = usize::from(self.actor().unwrap_or_default());
        out.extend(actions.iter().map(|&a| self.instinct_for(a, seat)));
    }

    fn clock(&self) -> u32 {
        self.turn.into()
    }

    fn scores(&self, out: &mut Vec<f32>) {
        let first = match self.outcome {
            Outcome::Open => judge(&features(self), &self.lib.weights),
            Outcome::Draw => 0.5,
            Outcome::Won(seat) => f32::from(1 - seat),
        };
        out.extend([first, 1. - first]);
    }
}
