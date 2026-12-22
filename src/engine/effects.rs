use super::*;

// Owner main phases including the cast turn. Resistance instead spans the
// next two opposing turns. Its cost modifier ticks on those end steps.
fn aura_duration(key: &str) -> Option<u8> {
    match key {
        "TTN_851" => Some(2),
        "CATA_480" | "BE_146" | "END_011" | "TIME_009t1" | "TIME_009t2" | "TIME_700" => Some(3),
        _ => None,
    }
}

/// Cards with rules of their own in the engine. They need no effect profile.
pub const SCRIPTED: &[&str] = &[
    "BE_146",
    "BE_193",
    "BE_208",
    "BE_283",
    "BE_285",
    "BE_287",
    "BE_349",
    "BE_572",
    "BE_703",
    "BE_733",
    "BE_855",
    "BE_861",
    "BE_996",
    "BE_EVENT_100",
    "CAP_004",
    "CATA_130",
    "CATA_136",
    "CATA_208",
    "CATA_213",
    "CATA_308",
    "CATA_467",
    "CATA_469",
    "CATA_480",
    "CATA_581",
    "CATA_585",
    "CORE_BT_187",
    "CORE_CFM_790",
    "CORE_DMF_067",
    "CORE_EDR_004_2026",
    "CORE_ETC_523",
    "CORE_EX1_197",
    "CORE_EX1_391",
    "CORE_GIL_623",
    "CORE_KAR_061",
    "CORE_RLK_062",
    "CORE_RLK_087",
    "CORE_SCH_713",
    "CORE_ULD_271",
    "CORE_UNG_205",
    "CS3_020",
    "DINO_411",
    "DINO_421",
    "EDR_453",
    "EDR_470",
    "EDR_810",
    "EDR_813",
    "EDR_814",
    "EDR_817",
    "EDR_849",
    "EDR_856",
    "END_004",
    "END_011",
    "END_012",
    "END_020",
    "FIR_953",
    "JAIL_118",
    "JAIL_202",
    "JAIL_430",
    "JAIL_454",
    "JAIL_460",
    "JAIL_507",
    "JAIL_513",
    "JAIL_720",
    "JAIL_800",
    "JAIL_850",
    "JAIL_860",
    "JAIL_866",
    "JAIL_912",
    "JAIL_EVENT_100",
    "RLK_503",
    "RLK_708",
    "RLK_720",
    "TIME_009",
    "TIME_009t1",
    "TIME_009t2",
    "TIME_019",
    "TIME_060",
    "TIME_618",
    "TIME_700",
    "TIME_701",
    "TIME_702",
    "TIME_715",
    "TIME_750",
    "TIME_875t1",
    "TLC_246",
    "TLC_255",
    "TLC_436",
    "TLC_603",
    "TLC_EVENT_400",
    "TLC_EVENT_402",
    "TTN_851",
];

impl World<'_> {
    pub(super) fn play(&mut self, s: Side, c: Card, target: Option<Character>) {
        let cat = self.cat;
        let d = &cat[c.def];
        self[s].locked = self[s].locked.saturating_add(d.overload);
        let src = match d.kind {
            Kind::Minion => {
                self[s].minions += 1;
                self[s].played_minion = true;
                // Only copies held at the time of this play charge.
                for h in &mut self.players[s as usize].hand {
                    if cat[h.card.def].key == "TIME_702" {
                        h.card.charged = true;
                    }
                }
                self.summon(s, c)
            }
            Kind::Weapon => {
                self.break_weapon(s);
                self[s].weapon = Some(Weapon {
                    def: c.def,
                    attack: c.attack,
                    durability: c.health.0.max(1) as u16,
                    tags: c.tags,
                });
                None
            }
            Kind::Hero => {
                self[s].gain_armor(u16::from(d.armor));
                None
            }
            Kind::Spell | Kind::Location => None,
        };
        let twice = src.is_some()
            && d.battlecry
            && (c.gift == Gift::Double || (self[s].zee && self[s].minions.is_multiple_of(5)));
        for _ in 0..=u8::from(twice) {
            if self.resolve(s, c, src, target).is_none() {
                self.gap(c.def, Fidelity::Omitted);
                break;
            }
        }
        if let Some(id) = src {
            if c.gift == Gift::Copy {
                let mut twin = Card::printed(cat, c.def);
                twin.attack = Attack(2);
                twin.health = Health(2);
                self.summon(s, twin);
            }
            for i in 0..self[s].board.len() {
                let u = self[s].board[i];
                if u.id == id || !u.active() || u.silent {
                    continue;
                }
                match cat[u.card.def].key.as_str() {
                    "EDR_849" => self.bonus(s, id),
                    "JAIL_850" => {
                        let body = self[s].unit_mut(id).unwrap();
                        body.buff(3, 3);
                        body.dormant = 1;
                    }
                    _ => (),
                }
            }
            self[s].beast |= d.beast;
            if (d.beast || d.undead)
                && let Some(n) = self[s].storm
            {
                if n == 2 {
                    self[s].storm = None;
                    self.fusion(s, cat.resolve("TLC_EVENT_400").unwrap_or(c.def));
                } else {
                    self[s].storm = Some(n + 1);
                }
            }
        }
        self[s].blood += u16::from(d.blood);
    }

    fn aura(&mut self, s: Side, k: CardId, turns: u8) {
        // Only the longest remaining duration matters to TIME_019. Other
        // aura effects still use their individual impact profiles.
        self[s].aura = self[s].aura.max(turns);
        if self.cat[k].key == "TTN_851" {
            self[s.other()].tax = self[s.other()].tax.max(turns);
        } else {
            self.resolve_profile(s, k, None, &self.cat[k].profile.effect, None);
        }
    }

    // A user-supplied ID may have the wrong card kind. A missing required
    // body makes that effect unresolved, without inventing a target.
    fn resolve(
        &mut self,
        s: Side,
        c: Card,
        src: Option<UnitId>,
        target: Option<Character>,
    ) -> Option<()> {
        let cat = self.cat;
        let t = s.other();
        let k = c.def;
        let d = &cat[k];
        let spell_hit = Damage(u16::from(c.spell_damage));
        if let Some(turns) = aura_duration(&d.key) {
            self.aura(s, k, turns);
            return Some(());
        }
        match d.key.as_str() {
            "_coin" => self[s].mana.0 = (self[s].mana.0 + 1).min(self.cap.0),
            "BE_208" => {
                self.draw_minion(s);
                for h in &mut self.players[s as usize].hand {
                    if cat[h.card.def].beast {
                        h.card.buff(2, 2);
                    }
                }
            }
            "JAIL_866" => {
                for _ in 0..2 {
                    if let Some(id) = self.draw_minion(s)
                        && self[s].crystals.0 >= 10
                    {
                        self.players[s as usize]
                            .hand
                            .iter_mut()
                            .find(|h| h.id == id)
                            .unwrap()
                            .card
                            .buff(3, 3);
                    }
                }
            }
            "CATA_136" => self.giants(s, 5, k),
            "JAIL_507" => {
                let pool = if self[s].crystals.0 >= 10 {
                    &self.pools.big_guards
                } else {
                    &self.pools.small_guards
                };
                self.summon_from(s, pool, k);
            }
            "TLC_EVENT_400" => self[s].storm = Some(0),
            "BE_855" => self[s].bonus += i32::from(c.attack.0),
            "TLC_603" => {
                let unit = src?;
                let id = self.draw(s);
                self[s].unit_mut(unit)?.linked = id;
            }
            "TIME_702" => {
                self.deal(s, target?, spell_hit, c.tags);
                if c.charged {
                    self[s].gain_armor(5);
                }
            }
            "TIME_715" => {
                self.draw(s);
                self.draw(s);
            }
            "TIME_750" => {
                self.deal(s, target?, spell_hit, c.tags);
                if self.players[s as usize].hand.iter().any(|h| {
                    cat[h.card.def].kind == Kind::Minion && self.view().cost(h.card).mana() >= 5
                }) {
                    self.draw_minion(s);
                }
            }
            "CATA_585" | "CORE_EX1_391" | "END_020" => {
                let Character::Minion(id) = target? else {
                    return None;
                };
                self.deal(s, Character::Minion(id), spell_hit, c.tags);
                let left = self[t].unit(id)?.hp.0;
                if d.key == "CATA_585" {
                    if left < 0 {
                        let excess = u8::try_from(-left).unwrap_or(u8::MAX);
                        self.receive(
                            s,
                            Card {
                                spell_damage: excess,
                                ..c
                            },
                        );
                    }
                } else if left > 0 {
                    self.draw(s);
                } else if d.key == "END_020" {
                    self.summon_from(s, &self.pools.ones, k);
                }
            }
            "TIME_701" => self.discover_deck(s, false),
            "EDR_856" => {
                self.gap(k, Fidelity::Estimated);
                self.discover_deck(s, true);
            }
            "CORE_EDR_004_2026" | "JAIL_EVENT_100" => {
                self.discover(s, k, src?, d.key == "CORE_EDR_004_2026")
            }
            // Their effects occur on a different event, at cost calculation,
            // or through a keyword. Never also apply an average on-play impact.
            "CATA_130" | "JAIL_202" | "BE_193" | "EDR_849" | "EDR_470" | "JAIL_860"
            | "JAIL_800" | "CS3_020" | "FIR_953" | "BE_349" | "TIME_875t1" | "BE_733"
            | "TLC_436" | "CORE_ETC_523" | "CORE_BT_187" | "DINO_421" | "JAIL_460" | "BE_861"
            | "BE_996" | "TLC_EVENT_402" | "JAIL_850" | "CATA_467" | "CATA_469" | "RLK_720"
            | "EDR_453" | "BE_285" | "BE_703" | "JAIL_720" | "CAP_004" => (),
            "TIME_618" => self[s].husk = true,
            "BE_572" => self[s].gain_armor(3),
            "RLK_503" => self[s].corpses.0 += 1,
            "BE_283" => {
                let n = self[s].corpses.0.min(4);
                self[s].corpses.0 -= n;
                self.area(s, n, true, src, c.tags);
            }
            "BE_EVENT_100" => {
                self.draw_minion(s);
                self.draw_minion(s);
                self[s].mana.0 = (self[s].mana.0 + 5).min(self[s].crystals.0);
                self[s].minions_only = true;
            }
            "BE_287" => {
                let unit = src?;
                // Tie-breaking and the scaling per prior rune are estimates.
                self.gap(k, Fidelity::Estimated);
                for _ in 0..6 + self[s].blood {
                    if self[t].hp.0 <= 0 {
                        break;
                    }
                    self.steal(s, 1);
                    self[s].unit_mut(unit)?.buff(0, 1);
                }
            }
            "CORE_CFM_790" => {
                if self[t].board.len() < BOARD {
                    let hand = &mut self.players[t as usize].hand;
                    let minions: Vec<_> = hand
                        .iter()
                        .enumerate()
                        .filter(|(_, h)| cat[h.card.def].kind == Kind::Minion)
                        .map(|(i, _)| i)
                        .collect();
                    if let Some(&i) = minions.choose(&mut self.rng) {
                        let card = hand.remove(i).card;
                        self.summon(t, card);
                    }
                }
            }
            "EDR_814" | "EDR_817" | "EDR_810" => {
                if d.key == "EDR_814" {
                    self.deal(s, target?, spell_hit, c.tags);
                }
                if d.key == "EDR_817" {
                    self.draw(s);
                    self.draw(s);
                }
                let mut leech = Card::token(cat, 0, 2, Tags::empty());
                leech.gift = Gift::Leech;
                self.summon(s, leech);
                if d.key != "EDR_814" {
                    self.summon(s, leech);
                }
            }
            "EDR_813" => {
                if let Some(v) = target {
                    self[s].corpses.0 -= 2;
                    self.deal(s, v, spell_hit, c.tags);
                } else {
                    for _ in 0..2 {
                        self.summon(s, Card::token(cat, 1, 1, Tags::empty()));
                    }
                }
            }
            "JAIL_454" => {
                let Character::Minion(v) = target? else {
                    return None;
                };
                for _ in 0..4 {
                    if let Some(id) = self.summon(s, Card::token(cat, 3, 1, Tags::LIFESTEAL))
                        && self[t].unit(v).is_some_and(Unit::active)
                    {
                        self.strike(s, Character::Minion(id), Character::Minion(v), true);
                    }
                }
            }
            "CORE_RLK_062" => {
                self.summon(s, c);
                self.summon(s, c);
            }
            "CORE_RLK_087" => {
                let max = self[t]
                    .board
                    .iter()
                    .filter(|u| u.active())
                    .map(|u| u.card.attack.0)
                    .max();
                let ties: Vec<_> = self[t]
                    .board
                    .iter()
                    .filter(|u| u.active() && Some(u.card.attack.0) == max)
                    .map(|u| u.id)
                    .collect();
                if let Some(&id) = ties.choose(&mut self.rng) {
                    self[t].unit_mut(id).unwrap().hp = Health(0);
                }
            }
            "CORE_KAR_061" => {
                self.draw_if(s, |c| cat[c.def].beast);
                self.draw_if(s, |c| cat[c.def].dragon);
                self.draw_if(s, |c| cat[c.def].murloc);
            }
            "CATA_213" => {
                if self.players[s as usize].hundred {
                    self.gap(k, Fidelity::Estimated);
                    let mut minions: Vec<_> = self.players[s as usize]
                        .deck
                        .iter_mut()
                        .filter(|c| cat[c.def].kind == Kind::Minion)
                        .collect();
                    for _ in 0..100 {
                        if minions.is_empty() {
                            break;
                        }
                        let i = self.rng.random_range(0..minions.len());
                        let a = i16::from(self.rng.random_bool(0.5));
                        minions[i].buff(a, 1 - i32::from(a));
                    }
                }
            }
            "RLK_708" => {
                self.draw(s);
            }
            "END_004" => {
                self.draw(s);
                self.draw(s);
            }
            "TLC_255" => self[s].crystals.0 = self[s].crystals.0.max(self[t].crystals.0),
            "JAIL_118" => {
                for p in BOTH {
                    for u in &mut self[p].board {
                        if u.active() && !cat[u.card.def].belongs_to(Class::Paladin) {
                            u.hp = Health(0);
                        }
                    }
                }
            }
            "TLC_246" => self[s].unit_mut(src?)?.card.tags.insert(Tags::WINDFURY),
            "TIME_009" => {
                let mut pulled = Vec::new();
                self.players[s as usize].deck.retain(|c| {
                    if let Some(turns) = aura_duration(&cat[c.def].key)
                        && !pulled.contains(&(c.def, turns))
                    {
                        pulled.push((c.def, turns));
                        return false;
                    }
                    true
                });
                for (id, turns) in pulled {
                    self.aura(s, id, turns);
                }
            }
            "TIME_019" => {
                if self[s].aura > 0 {
                    self.area(s, 3, false, None, c.tags);
                    self.deal(s, Character::Hero(t), Damage(3), c.tags);
                }
            }
            "CORE_SCH_713" => self[t].tax = self[t].tax.max(1),
            "CORE_DMF_067" => {
                self.draw(s);
                self.draw(t);
            }
            "CORE_GIL_623" => {
                let n = self.players[t as usize].hand.len() as i32;
                self[s].unit_mut(src?)?.buff(0, -n);
            }
            "CORE_ULD_271" => self.deal(s, Character::Minion(src?), Damage(3), Tags::empty()),
            "CORE_UNG_205" => {
                if let Some(u) = self[t]
                    .board
                    .iter_mut()
                    .filter(|u| u.visible())
                    .max_by_key(|u| u.threat())
                {
                    u.frozen = true;
                } else {
                    self[t].frozen = true;
                }
            }
            "DINO_411" => {
                self.draw_if(s, |c| cat[c.def].kind == Kind::Minion && c.attack.0 == 0);
            }
            "JAIL_430" => {
                for _ in self.players[s as usize].hand.len()..HAND {
                    self.draw(s);
                }
            }
            "JAIL_513" => {
                let n = self.players[s as usize].hand.len() as i32;
                self[s].unit_mut(src?)?.buff(0, n);
            }
            "CORE_EX1_197" => {
                for p in BOTH {
                    for u in &mut self[p].board {
                        if u.active() && u.card.attack.0 >= 5 {
                            u.hp = Health(0);
                        }
                    }
                }
            }
            "CATA_308" => self.area(s, 4, true, None, c.tags),
            "CATA_581" => self.area(
                s,
                1 + (self[s].board.len() + self[t].board.len()) as u16,
                true,
                None,
                c.tags,
            ),
            _ => self.resolve_profile(s, k, src, &d.profile.effect, target),
        }
        Some(())
    }

    fn lowest(&mut self, t: Side) -> Character {
        let minimum = self[t]
            .board
            .iter()
            .filter(|u| u.active())
            .map(|u| u.hp.0)
            .fold(self[t].hp.0, i32::min);
        let mut choices = vec![];
        if self[t].hp.0 == minimum {
            choices.push(Character::Hero(t));
        }
        choices.extend(
            self[t]
                .board
                .iter()
                .filter(|u| u.active() && u.hp.0 == minimum)
                .map(|u| Character::Minion(u.id)),
        );
        *choices.choose(&mut self.rng).unwrap()
    }

    fn steal(&mut self, s: Side, n: u16) {
        let t = s.other();
        let target = self.lowest(t);
        match target {
            Character::Hero(_) => {
                self[t].hp.0 -= i32::from(n);
                self[t].maximum.0 -= i32::from(n);
            }
            Character::Minion(id) => self[t].unit_mut(id).unwrap().buff(0, -i32::from(n)),
        }
        self.emit(Event::Steal { target, amount: n });
    }

    pub(super) fn end(&mut self, s: Side) {
        let cat = self.cat;
        let t = s.other();
        for i in 0..self[s].board.len() {
            let u = self[s].board[i];
            if !u.active() || u.silent {
                continue;
            }
            if u.card.gift == Gift::Expire {
                self[s].board[i].hp = Health(0);
                continue;
            }
            if u.card.gift == Gift::Leech && self[t].hp.0 > 0 {
                let n = 1 + self[s].aura_count(cat, "EDR_810") as u16;
                self.steal(s, n);
                self[s].hp.0 += i32::from(n);
                self[s].maximum.0 += i32::from(n);
            }
            let k = u.card.def;
            match cat[k].key.as_str() {
                "RLK_720" => {
                    let victim = self.lowest(t);
                    self.strike(s, Character::Minion(u.id), victim, true);
                }
                "EDR_453" => {
                    let awake: Vec<_> = self[t]
                        .board
                        .iter()
                        .filter(|v| v.active())
                        .copied()
                        .collect();
                    if let Some(v) = awake.choose(&mut self.rng) {
                        let excess = if v.has(Tags::DIVINE_SHIELD) {
                            0
                        } else {
                            u.card.attack.0.saturating_sub(v.hp.0 as u16)
                        };
                        self.strike(s, Character::Minion(u.id), Character::Minion(v.id), true);
                        self.deal(s, Character::Hero(t), Damage(excess), u.card.tags);
                    }
                }
                "EDR_810" => (),
                _ => {
                    if let Some(e) = cat[k].profile.effect.end.as_deref() {
                        self.resolve_profile(s, k, Some(u.id), e, None);
                    }
                }
            }
        }
        self[s].frozen = false;
        self[s].tax = self[s].tax.saturating_sub(1);
        for u in &mut self[s].board {
            u.frozen = false;
        }
    }
}
