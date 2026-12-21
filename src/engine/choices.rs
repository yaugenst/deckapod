use super::*;
use rand::seq::index::sample;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct ClassPools {
    pub any: Vec<CardId>,
    minions: Vec<CardId>,
    beasts: Vec<CardId>,
}

#[derive(Default)]
pub struct Pools {
    pub(super) by_class: HashMap<Class, ClassPools>,
    pub(crate) weapons: Vec<CardId>,
    pub(super) gods: Vec<CardId>,
    pub(super) ones: Vec<CardId>,
    pub(super) sixes: Vec<CardId>,
    pub giants: Vec<CardId>,
    pub(super) small_guards: Vec<CardId>,
    pub(super) big_guards: Vec<CardId>,
    beasts: Vec<CardId>,
}

impl Pools {
    pub fn new(cat: &Catalog) -> Self {
        use Class::*;
        let mut p = Self::default();
        for (k, c) in cat.iter().filter(|(_, c)| c.standard) {
            if c.old_god {
                p.gods.push(k);
            }
            if !c.available {
                continue;
            }
            for hero in [
                Druid,
                DeathKnight,
                DemonHunter,
                Hunter,
                Mage,
                Paladin,
                Priest,
                Rogue,
                Shaman,
                Warlock,
                Warrior,
            ] {
                if !c.allowed(hero) {
                    continue;
                }
                let pool = p.by_class.entry(hero).or_default();
                pool.any.push(k);
                if c.kind == Kind::Minion {
                    pool.minions.push(k);
                    if c.beast && c.key != "CORE_EDR_004_2026" {
                        pool.beasts.push(k);
                    }
                }
            }
            if c.kind == Kind::Weapon {
                p.weapons.push(k);
            }
            if c.kind != Kind::Minion {
                continue;
            }
            if c.cost == 1 {
                p.ones.push(k);
            }
            if c.cost == 6 {
                p.sixes.push(k);
            }
            if c.cost >= 8 {
                p.giants.push(k);
            }
            if c.beast && c.cost <= 5 {
                p.beasts.push(k);
            }
            if c.tags.contains(Tags::TAUNT) {
                match c.cost {
                    2 => p.small_guards.push(k),
                    6 => p.big_guards.push(k),
                    _ => (),
                }
            }
        }
        p
    }
}

// Scoring offers only receives the face-up choices and observable information.
fn value(view: View<'_>, c: Card) -> i32 {
    let d = &view.cat[c.def];
    let a = i32::from(c.attack.0);
    let cost = i32::from(c.cost.0);
    let mut score = match d.key.as_str() {
        "TIME_702" if view.enemy.effective() <= 6 => 200,
        "BE_208" => 90,
        "JAIL_866" if view.me.crystals.0 >= 9 => 70,
        _ if d.kind != Kind::Minion => 20,
        _ => {
            10 * a + 6 * c.health.0 - 16 * cost
                + 25 * i32::from(c.tags.contains(Tags::DIVINE_SHIELD))
                + 20 * i32::from(c.tags.contains(Tags::WINDFURY))
                + 16 * i32::from(c.tags.contains(Tags::REBORN))
                + 17 * i32::from(c.tags.contains(Tags::TAUNT))
                + 27 * i32::from(c.tags.contains(Tags::POISONOUS))
                + 30 * i32::from(c.tags.contains(Tags::RUSH) && !view.enemy.board.is_empty())
                + 16 * a * i32::from(c.tags.contains(Tags::CHARGE) || d.key == "BE_855")
                + 20 * i32::from(matches!(
                    d.key.as_str(),
                    "CORE_EDR_004_2026" | "JAIL_EVENT_100" | "EDR_849"
                ))
        }
    };
    let next = if view.me.chef && view.me.turn >= 5 {
        10
    } else {
        view.me.crystals.0 + 1
    };
    score += 20 * i32::from(c.cost.0 <= view.me.mana.0) - 14 * (cost - i32::from(next)).max(0);
    score + 15 * i32::from(matches!(c.gift, Gift::Copy | Gift::Double | Gift::Return))
}

impl World<'_> {
    pub(super) fn generated(&mut self, s: Side, pool: &[CardId], src: CardId) {
        if let Some(&k) = pool.choose(&mut self.rng) {
            self.receive(s, Card::printed(self.cat, k));
        } else {
            self.gap(src, Fidelity::Omitted);
        }
    }
    pub(super) fn summon_from(&mut self, s: Side, pool: &[CardId], src: CardId) {
        if let Some(&k) = pool.choose(&mut self.rng) {
            self.summon(s, Card::printed(self.cat, k));
        } else {
            self.gap(src, Fidelity::Omitted);
        }
    }

    pub(super) fn bonus(&mut self, s: Side, id: UnitId) {
        let Some(u) = self[s].unit(id) else {
            return;
        };
        let old = u.card.tags;
        let mut options = [
            Tags::TAUNT,
            Tags::WINDFURY,
            Tags::DIVINE_SHIELD,
            Tags::POISONOUS,
            Tags::ELUSIVE,
            Tags::RUSH,
            Tags::LIFESTEAL,
            Tags::REBORN,
        ];
        let mut n = 0;
        for tag in options {
            if !old.contains(tag) && !(tag == Tags::RUSH && old.contains(Tags::CHARGE)) {
                options[n] = tag;
                n += 1;
            }
        }
        if let Some(tag) = options[..n].choose(&mut self.rng) {
            self[s].unit_mut(id).unwrap().card.tags.insert(*tag);
        }
    }

    pub fn giants(&mut self, s: Side, n: usize, src: CardId) {
        for _ in 0..n {
            let Some(&k) = self.pools.giants.choose(&mut self.rng) else {
                self.gap(src, Fidelity::Omitted);
                return;
            };
            let mut c = Card::printed(self.cat, k);
            c.buff(c.attack.0 as i16, c.health.0);
            let deck = &mut self.players[s as usize].deck;
            let at = self.rng.random_range(0..=deck.len());
            deck.insert(at, c);
        }
    }

    fn gift(&mut self, mut c: Card) -> Card {
        let n = if self.cat[c.def].battlecry { 11 } else { 10 };
        match self.rng.random_range(0..n) {
            0 => {
                c.buff(3, 0);
                c.tags.insert(Tags::LIFESTEAL);
            }
            1 => {
                c.buff(2, 2);
                c.tags.insert(Tags::ELUSIVE);
            }
            2 => {
                c.cost.0 = c.cost.0.saturating_sub(2);
                c.buff(-2, 0);
            }
            3 => {
                c.buff(0, 4);
                c.tags.insert(Tags::TAUNT);
            }
            4 => c.gift = Gift::Draw,
            5 => c.gift = Gift::Copy,
            6 => c.tags.insert(Tags::CHARGE),
            7 => {
                c.gift = Gift::Top;
                c.buff(4, 5);
            }
            8 => {
                c.gift = Gift::Return;
                c.tags.insert(Tags::REBORN);
            }
            9 => c.tags.insert(Tags::DIVINE_SHIELD | Tags::WINDFURY),
            _ => c.gift = Gift::Double,
        }
        c
    }

    fn keep(&mut self, s: Side, mut c: Card) {
        if c.gift == Gift::Top {
            c.gift = Gift::None;
            self.players[s as usize].deck.push(c);
        } else {
            self.receive(s, c);
        }
    }

    pub(super) fn discover_deck(&mut self, s: Side, with_gift: bool) {
        let deck = &self.players[s as usize].deck;
        let allowed: Vec<_> = deck
            .iter()
            .enumerate()
            .filter(|(_, c)| !with_gift || self.cat[c.def].kind == Kind::Minion)
            .map(|(i, _)| i)
            .collect();
        let mut offers: Vec<_> = allowed
            .choose_multiple(&mut self.rng, 3)
            .map(|&i| (i, deck[i]))
            .collect();
        if with_gift {
            for (_, c) in &mut offers {
                *c = self.gift(*c);
            }
        }
        let Some(&(chosen, c)) = offers.iter().max_by_key(|(_, c)| value(self.view(), *c)) else {
            return;
        };
        let deck = &mut self.players[s as usize].deck;
        if with_gift {
            deck.remove(chosen);
        } else {
            // Index by physical slot so identical copies and buffs stay distinct.
            let mut indices: Vec<_> = offers.iter().map(|(i, _)| *i).collect();
            indices.sort_unstable();
            for i in indices.into_iter().rev() {
                deck.remove(i);
            }
            for (i, c) in offers {
                if i != chosen {
                    deck.insert(0, c);
                }
            }
        }
        self.keep(s, c);
    }

    pub(super) fn discover(&mut self, s: Side, k: CardId, src: UnitId, with_gift: bool) {
        self.gap(k, Fidelity::Estimated);
        let Some(p) = self.pools.by_class.get(&self[s].class) else {
            self.gap(k, Fidelity::Omitted);
            return;
        };
        let candidates = if with_gift { &p.beasts } else { &p.minions };
        if candidates.is_empty() {
            self.gap(k, Fidelity::Omitted);
            return;
        }
        for attempt in 0..=1 {
            let mut offers: Vec<_> = candidates
                .choose_multiple(&mut self.rng, 3)
                .map(|&key| Card::printed(self.cat, key))
                .collect();
            if with_gift {
                for c in &mut offers {
                    *c = self.gift(*c);
                    if self[s].kindred {
                        c.cost.0 = c.cost.0.saturating_sub(1);
                    }
                }
            } else if self.rng.random_bool(0.75) || offers.len() == 1 {
                self[s].unit_mut(src).unwrap().buff(1, 1);
                self.receive(s, offers[0]);
                return;
            } else {
                offers.remove(0);
            }
            let best = offers
                .into_iter()
                .max_by_key(|c| value(self.view(), *c))
                .unwrap();
            if !with_gift || attempt == 1 || value(self.view(), best) >= 48 {
                self.keep(s, best);
                break;
            }
        }
    }

    pub(super) fn fusion(&mut self, s: Side, k: CardId) {
        // A two-pick approximation over the supplied pool. No Wild-only table.
        self.gap(k, Fidelity::Estimated);
        let pool = &self.pools.beasts;
        if pool.is_empty() {
            self.gap(k, Fidelity::Omitted);
            return;
        }
        let mut base: Option<Card> = None;
        for _ in 0..2 {
            let sample = sample(&mut self.rng, pool.len(), 3.min(pool.len()));
            base = sample
                .iter()
                .map(|i| {
                    let mut c = Card::printed(self.cat, pool[i]);
                    if let Some(mut first) = base {
                        first.buff(c.attack.0 as i16, c.health.0);
                        first.cost.0 = (first.cost.0 + c.cost.0).saturating_sub(3);
                        first.tags |= c.tags;
                        first.fused = true;
                        c = first;
                    }
                    c
                })
                .max_by_key(|c| value(self.view(), *c));
        }
        self.receive(s, base.unwrap());
    }
}
