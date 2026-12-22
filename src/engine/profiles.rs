//! Numeric impact estimates supplied independently from the engine.
//! No matching on printed text. A profile is a fallback for an unresolved ID.
use super::*;
use crate::catalog::{Grade, Resource};

impl<'a> World<'a> {
    pub(super) fn resolve_profile(
        &mut self,
        s: Side,
        k: CardId,
        src: Option<UnitId>,
        e: &'a Effect,
        aim: Option<Character>,
    ) {
        match self.cat[k].profile.grade {
            Grade::Estimate => self.gap(k, Fidelity::Estimated),
            Grade::Omitted => {
                self.gap(k, Fidelity::Omitted);
                return;
            }
            _ => (),
        }
        self.effect(s, k, src, e, aim, false);
    }

    fn number(&mut self, x: f64) -> u16 {
        let n = x as u16;
        n.saturating_add(u16::from(x.fract() > 0. && self.rng.random_bool(x.fract())))
    }

    fn stats(&mut self, v: [f64; 2]) -> (i16, i32) {
        (self.number(v[0]) as i16, i32::from(self.number(v[1])))
    }

    pub(super) fn area(&mut self, s: Side, n: u16, both: bool, except: Option<UnitId>, tags: Tags) {
        for who in [s.other(), s] {
            if s == who && !both {
                break;
            }
            for i in 0..self[who].board.len() {
                let u = self[who].board[i];
                if u.active() && except != Some(u.id) {
                    if n >= 90 {
                        self[who].board[i].hp = Health(0);
                    } else {
                        self.deal(s, Character::Minion(u.id), Damage(n), tags);
                    }
                }
            }
        }
    }

    pub(super) fn effect(
        &mut self,
        s: Side,
        k: CardId,
        src: Option<UnitId>,
        e: &'a Effect,
        // The target a player picked. Without one the engine chooses.
        aim: Option<Character>,
        delayed: bool,
    ) {
        if e.delay > 0 && !delayed {
            self.delayed
                .push((s, self[s].turn + u16::from(e.delay), k, e));
            return;
        }
        if e.chance < 1. && !self.rng.random_bool(e.chance) {
            return;
        }
        let cat = self.cat;
        let t = s.other();
        let spell = cat[k].kind == Kind::Spell;
        let mut tags = cat[k].tags | e.flags;
        if let Some(id) = src {
            let (a, h) = self.stats(e.self_buff);
            if let Some(u) = self[s].unit_mut(id) {
                u.card.tags.insert(e.flags);
                if e.dormant != 0 {
                    u.dormant = e.dormant;
                }
                u.buff(a, h);
                tags = u.card.tags;
            }
        }
        if let Some(b) = e.body {
            for _ in 0..usize::from(self.number(b.count)).min(BOARD - self[s].board.len()) {
                let (a, h) = self.stats([b.attack, b.health]);
                self.summon(s, Card::token(cat, a as u16, h.max(1), b.tags));
            }
        }
        if e.buff != [0.; 2] || !e.grant.is_empty() {
            let (a, h) = self.stats(e.buff);
            if let Some(u) = self[s]
                .board
                .iter_mut()
                .filter(|u| u.active() && Some(u.id) != src)
                .max_by_key(|u| u.threat() + 30 * i32::from(u.ready()))
            {
                u.buff(a, h);
                u.card.tags.insert(e.grant);
            }
        }
        if e.team != [0.; 2] {
            for i in 0..self[s].board.len() {
                if self[s].board[i].active() {
                    let (a, h) = self.stats(e.team);
                    self[s].board[i].buff(a, h);
                }
            }
        }
        if e.hand != [0.; 2] {
            for i in 0..self.players[s as usize].hand.len() {
                if cat[self.players[s as usize].hand[i].card.def].kind == Kind::Minion {
                    let (a, h) = self.stats(e.hand);
                    self.players[s as usize].hand[i].card.buff(a, h);
                }
            }
        }
        for (i, x) in [e.silence, e.kill, e.freeze].into_iter().enumerate() {
            let n = self.number(x);
            if n == 0 {
                continue;
            }
            if let (2, Some(Character::Hero(who))) = (i, aim) {
                self[who].frozen = true;
                continue;
            }
            let mut candidates: Vec<_> = self[t]
                .board
                .iter_mut()
                .filter(|u| match aim {
                    Some(aim) => aim == Character::Minion(u.id),
                    None => u.visible() && !(spell && u.has(Tags::ELUSIVE)),
                })
                .collect();
            candidates.sort_by_key(|u| -u.threat());
            for u in candidates.into_iter().take(usize::from(n)) {
                match i {
                    0 => {
                        let printed = Card::printed(cat, u.card.def);
                        u.card.tags = Tags::empty();
                        u.card.gift = Gift::None;
                        u.silent = true;
                        u.frozen = false;
                        if u.card.def != cat.token {
                            u.card.attack = printed.attack;
                            u.card.health = printed.health;
                            u.hp.0 = u.hp.0.min(printed.health.0);
                        }
                    }
                    1 => u.hp = Health(0),
                    _ => u.frozen = true,
                }
            }
        }
        if e.sweep > 0. || e.area > 0. {
            let n = self.number(e.sweep.max(e.area));
            self.area(s, n, e.sweep > 0., None, tags);
        }
        for (x, face) in [(e.hit, false), (e.damage, true)] {
            let n = self.number(x);
            if n == 0 {
                continue;
            }
            if let Some(aim) = aim {
                self.deal(s, aim, Damage(n), tags);
                continue;
            }
            let enemy = &self[t];
            let best = enemy
                .board
                .iter()
                .filter(|u| u.visible() && !(spell && u.has(Tags::ELUSIVE)))
                .max_by_key(|u| {
                    u.threat()
                        + 20 * i32::from(u.hp.0 <= i32::from(n))
                        + 30 * i32::from(u.has(Tags::TAUNT))
                        - 30 * i32::from(u.has(Tags::DIVINE_SHIELD))
                });
            let priority = face
                && (enemy.effective() <= i32::from(n)
                    || best.is_none_or(|u| enemy.effective() <= 6 && !u.has(Tags::TAUNT)));
            if priority {
                self.deal(s, Character::Hero(t), Damage(n), tags);
            } else if let Some(u) = best {
                self.deal(s, Character::Minion(u.id), Damage(n), tags);
            }
        }
        let face = self.number(e.face);
        self.deal(s, Character::Hero(t), Damage(face), tags);
        let split = self.number(e.split);
        self.split(s, split, tags);
        let heal = self.number(e.heal);
        if heal > 0 {
            self[s].heal(heal);
        }
        let armor = self.number(e.armor);
        self[s].gain_armor(armor);
        if e.hurt > 0. && cat[k].resource == Resource::Mana {
            let n = self.number(e.hurt);
            self.deal(s, Character::Hero(s), Damage(n), Tags::empty());
        }
        self[s].bonus += i32::from(self.number(e.hero));
        for _ in 0..self.number(e.draw) {
            self.draw(s);
        }
        for _ in 0..self.number(e.get) {
            if let Some(pool) = self.pools.by_class.get(&self[s].class) {
                self.generated(s, &pool.any, k);
            } else {
                self.gap(k, Fidelity::Omitted);
            }
        }
        let discard = self.number(e.discard);
        let hand = &mut self.players[s as usize].hand;
        for _ in 0..hand.len().min(usize::from(discard)) {
            hand.remove(self.rng.random_range(0..hand.len()));
        }
        self[s].crystals.0 = self[s]
            .crystals
            .0
            .saturating_add(self.number(e.ramp) as u8)
            .min(self.cap.0);
        self[s].mana.0 = self[s]
            .mana
            .0
            .saturating_add(self.number(e.mana) as u8)
            .min(self.cap.0);
        let discount = self.number(e.cheaper) as u8;
        if discount > 0
            && let Some(h) = self.players[s as usize]
                .hand
                .iter_mut()
                .max_by_key(|h| h.card.cost.0)
        {
            h.card.cost.0 = h.card.cost.0.saturating_sub(discount);
        }
        if let Some(extra) = e.extra.as_deref() {
            self.effect(s, k, src, extra, None, false);
        }
    }
}
