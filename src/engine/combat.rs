use super::*;

/// Combat damage and Health transfer use different rules. Attacks record both
/// combatants' stats before damage so a dying defender still retaliates.
impl World<'_> {
    pub(super) fn deal(&mut self, source: Side, to: Character, amount: Damage, tags: Tags) {
        let mut n = amount.0;
        if n == 0 {
            return;
        }
        let remaining = match to {
            Character::Hero(s) => {
                let p = &mut self[s];
                let absorbed = n.min(p.armor.0);
                p.armor.0 -= absorbed;
                p.hp.0 -= i32::from(n - absorbed);
                p.hp
            }
            Character::Minion(id) => {
                let cat = self.cat;
                let owner = if self[source].unit(id).is_some() {
                    source
                } else {
                    source.other()
                };
                let Some(u) = self[owner].unit_mut(id) else {
                    return;
                };
                if !u.active() {
                    return;
                }
                if u.has(Tags::DIVINE_SHIELD) {
                    u.card.tags.remove(Tags::DIVINE_SHIELD);
                    n = 0;
                } else {
                    if !u.silent {
                        n = match cat[u.card.def].key.as_str() {
                            "CATA_208" => n.saturating_add(1),
                            "TIME_060" => n.saturating_mul(2),
                            _ => n,
                        }
                    }
                    u.hp.0 -= i32::from(n);
                    if tags.contains(Tags::POISONOUS) {
                        u.hp.0 = u.hp.0.min(0);
                    }
                }
                u.hp
            }
        };
        self.emit(Event::Hit {
            target: to,
            amount: Damage(n),
            remaining,
        });
        if n > 0 && tags.contains(Tags::LIFESTEAL) {
            self[source].heal(n);
        }
    }

    pub(super) fn split(&mut self, s: Side, damage: u16, tags: Tags) {
        for _ in 0..damage {
            let enemy = s.other();
            let count = self[enemy].board.iter().filter(|u| u.active()).count();
            let index = self.rng.random_range(0..=count);
            let target = self[enemy]
                .board
                .iter()
                .filter(|u| u.active())
                .nth(index)
                .map_or(Character::Hero(enemy), |u| Character::Minion(u.id));
            self.deal(s, target, Damage(1), tags);
        }
    }

    pub(super) fn strike(&mut self, s: Side, from: Character, to: Character, forced: bool) {
        let t = s.other();
        let defender = match to {
            Character::Hero(_) => None,
            Character::Minion(id) => self[t].unit(id).map(|u| u.card),
        };
        let (attack, tags, src) = match from {
            Character::Hero(_) => {
                let a = self[s].attack(self.cat);
                self[s].swung = true;
                (a, self[s].weapon.map_or(Tags::empty(), |w| w.tags), None)
            }
            Character::Minion(id) => {
                let u = self[s].unit_mut(id).unwrap();
                // A triggered follow-up uses an independent attack allowance.
                if !forced {
                    u.swings += 1;
                }
                u.card.tags.remove(Tags::STEALTH);
                (u.card.attack, u.card.tags, Some((id, u.card.def)))
            }
        };
        self.emit(Event::Strike {
            attacker: from,
            target: to,
            attack,
            forced,
        });
        self.deal(s, to, Damage(attack.0), tags);
        if let Some(victim) = defender {
            self.deal(t, from, Damage(victim.attack.0), victim.tags);
        }
        if let Some((id, k)) = src {
            if self.cat[k].key == "CATA_469" && self[s].unit(id).is_some_and(|u| !u.silent) {
                self[s].mana.0 = self[s]
                    .mana
                    .0
                    .saturating_add(attack.0.min(255) as u8)
                    .min(self[s].crystals.0);
            }
            if defender.is_some()
                && self.cat[k].key == "FIR_953"
                && self[s].unit(id).is_some_and(|u| u.active() && !u.silent)
            {
                self.split(s, attack.0, tags);
            }
            return;
        }
        // A hero may be below zero pending the death checkpoint. Subsequent
        // attack triggers land on that same hero before a saved life resolves.
        for i in 0..self[s].board.len() {
            let u = self[s].board[i];
            if u.active()
                && !u.silent
                && self.cat[u.card.def].key == "CS3_020"
                && (match to {
                    Character::Hero(_) => true,
                    Character::Minion(id) => self[t].unit(id).is_some_and(Unit::active),
                })
            {
                self.strike(s, Character::Minion(u.id), to, true);
            }
        }
        if let Some(mut w) = self[s].weapon {
            match self.cat[w.def].key.as_str() {
                "BE_349" => {
                    for _ in 0..2 {
                        self.summon(s, Card::token(self.cat, 2, 1, Tags::RUSH));
                    }
                }
                "CATA_467" => {
                    let awake: Vec<_> = self[s]
                        .board
                        .iter()
                        .filter(|u| u.active())
                        .map(|u| u.id)
                        .collect();
                    if let Some(&id) = awake.choose(&mut self.rng) {
                        self[s].unit_mut(id).unwrap().buff(2, 0);
                    }
                }
                "TIME_875t1" => {
                    let cat = self.cat;
                    for p in BOTH {
                        self.draw_if(p, |c| cat[c.def].elite);
                    }
                }
                _ => (),
            }
            w.durability = w.durability.saturating_sub(1);
            if w.durability == 0 {
                self.break_weapon(s);
            } else {
                self[s].weapon = Some(w);
            }
        }
    }

    pub(super) fn break_weapon(&mut self, s: Side) {
        let Some(w) = self[s].weapon.take() else {
            return;
        };
        self.emit(Event::Break { side: s });
        let def = &self.cat[w.def];
        if def.key == "TLC_EVENT_402" {
            for who in BOTH {
                for u in &mut self[who].board {
                    if u.active() {
                        u.hp = Health(0);
                    }
                }
            }
        } else if let Some(e) = def.profile.effect.death.as_deref() {
            self.resolve_profile(s, w.def, None, e, None);
        }
    }

    pub(super) fn settle(&mut self, active: Side) {
        loop {
            let mut dead = vec![];
            for s in BOTH {
                self[s].board.retain(|u| {
                    if u.hp.0 > 0 {
                        return true;
                    }
                    dead.push((s, *u));
                    false
                });
            }
            if dead.is_empty() {
                break;
            }
            // Free all slots, grant all corpses, then resolve in summon order.
            dead.sort_by_key(|(_, u)| u.id.0);
            for (s, u) in &dead {
                self.deaths += 1;
                self[*s].corpses.0 += 1;
                self.emit(Event::Death { unit: u.id });
            }
            for (s, u) in dead {
                if active != s {
                    for i in 0..self[active].board.len() {
                        let survivor = self[active].board[i];
                        if survivor.active()
                            && !survivor.silent
                            && self.cat[survivor.card.def].key == "BE_996"
                        {
                            self[active].board[i].buff(2, 2);
                            self.bonus(active, survivor.id);
                        }
                    }
                }
                if !u.silent {
                    self.on_death(s, u);
                }
            }
        }
        for s in BOTH {
            if self[s].hp.0 <= 0 && self[s].husk {
                self[s].husk = false;
                let n = self[s].corpses.0.min(20);
                self[s].corpses.0 -= n;
                if n > 0 {
                    self[s].hp = Health(i32::from(n));
                    self.emit(Event::Revive {
                        side: s,
                        spent: Corpses(n),
                        remaining: self[s].hp,
                    });
                }
            }
        }
        self.outcome = match (self[Side::Us].hp.0 <= 0, self[Side::Them].hp.0 <= 0) {
            (true, true) => Outcome::Draw,
            (true, false) => Outcome::Loss,
            (false, true) => Outcome::Win,
            (false, false) => Outcome::Open,
        };
    }

    fn on_death(&mut self, s: Side, u: Unit) {
        let cat = self.cat;
        let k = u.card.def;
        if let Some(id) = u.linked {
            self.players[s as usize].hand.retain(|c| c.id != id);
        }
        if u.card.gift == Gift::Draw {
            self.draw(s);
            self.draw(s);
        }
        match cat[k].key.as_str() {
            "TLC_603" => (), // The linked discard was resolved before any draws.
            "DINO_421" => {
                let p = &mut self.players[s as usize];
                for c in p.hand.iter_mut().map(|h| &mut h.card).chain(&mut p.deck) {
                    if cat[c.def].kind == Kind::Minion {
                        c.buff(3, 3);
                    }
                }
            }
            "JAIL_460" => self.generated(s, &self.pools.weapons, k),
            "BE_572" => self[s].gain_armor(3),
            "BE_861" => self[s].heal(3),
            "JAIL_720" => {
                self.receive(s, Card::printed(cat, cat.coin));
            }
            "CORE_DMF_067" => {
                self.draw(s);
                self.draw(s.other());
            }
            "RLK_708" => {
                self.draw(s);
            }
            "CAP_004" => {
                self.draw(s.other());
                self.draw(s.other());
            }
            "BE_703" => {
                if self.players[s as usize]
                    .deck
                    .iter()
                    .any(|c| cat[c.def].old_god)
                {
                    self.draw_if(s, |c| cat[c.def].old_god);
                } else {
                    self.generated(s, &self.pools.gods, k);
                }
            }
            "JAIL_912" => {
                self[s].heal(6);
                self.summon_from(s, &self.pools.sixes, k);
            }
            _ => {
                if let Some(e) = cat[k].profile.effect.death.as_deref() {
                    self.resolve_profile(s, k, None, e, None);
                } else if cat[k].deathrattle {
                    // A summoned or observed body may never have gone through play.
                    self.gap(k, Fidelity::Omitted);
                }
            }
        }
        if u.has(Tags::REBORN) {
            let mut c = if u.card.gift == Gift::Return || k == cat.token || u.card.fused {
                u.card
            } else {
                Card::printed(cat, k)
            };
            c.tags.remove(Tags::REBORN);
            c.gift = Gift::None;
            if let Some(id) = self.summon(s, c) {
                if u.card.gift != Gift::Return {
                    self[s].unit_mut(id).unwrap().hp = Health(1);
                }
                self.emit(Event::Reborn { old: u.id, new: id });
            }
        }
    }
}
