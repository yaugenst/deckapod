//! One deterministic decision at a time. Reconsider after each resolved action,
//! including draws, forced attacks, deaths and changes in cost.
use crate::catalog::{Class, Grade, Kind, Tags};
use crate::state::{Action, BOARD, Character, Gift, HAND, Held, Public, Unit};
use crate::view::View;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Style {
    Balanced,
    Pressure,
    Control,
}

pub(crate) fn choose(view: View<'_>, style: Style, combat_only: bool) -> Action {
    if view.me.hp.0 <= 0 || view.enemy.hp.0 <= 0 {
        return Action::End;
    }
    // Let the usual affordability and targeting rules decide whether an extra
    // mana would actually unlock a play. A taxed Coin buys no extra mana.
    let coin = view.hand.iter().find(|h| {
        !combat_only
            && h.card.def == view.cat.coin
            && view.playable(h.card)
            && view.cost(h.card).mana() == 0
    });
    let mut funded;
    let v = if coin.is_some() {
        funded = view.me.clone();
        funded.mana.0 += 1;
        View {
            me: &funded,
            ..view
        }
    } else {
        view
    };
    let action = finish(v, combat_only)
        .or_else(|| staff_clear(v, combat_only))
        .or_else(|| {
            if combat_only {
                None
            } else {
                develop(v, style, view.me.mana.0)
            }
        })
        .unwrap_or_else(|| fight(view, style));
    debug_assert!(v.validate(action).is_ok());
    if let Some(h) = coin
        && view.validate(action).is_err()
    {
        return Action::Play(h.id, None);
    }
    action
}

// Break the Staff before committing new bodies to a losing board. With one
// durability left, a safe swing also clears and preserves the replacement.
fn staff_clear(v: View<'_>, combat_only: bool) -> Option<Action> {
    let w = v.me.weapon?;
    let value = |p: &Public| {
        p.board
            .iter()
            .filter(|u| u.active())
            .map(Unit::threat)
            .sum::<i32>()
    };
    if v.cat[w.def].key != "TLC_EVENT_402" || value(v.enemy) <= value(v.me) {
        return None;
    }
    if w.durability == 1 {
        if v.legal_attack(v.hero(), v.face()) {
            return Some(Action::Attack(v.hero(), v.face()));
        }
        if let Some(t) = v
            .enemy
            .board
            .iter()
            .filter(|u| {
                i32::from(u.card.attack.0) < v.me.effective()
                    && v.legal_attack(v.hero(), Character::Minion(u.id))
            })
            .min_by_key(|u| u.card.attack.0)
        {
            return Some(Action::Attack(v.hero(), Character::Minion(t.id)));
        }
    }
    if combat_only {
        return None;
    }
    v.hand
        .iter()
        .filter(|h| v.cat[h.card.def].kind == Kind::Weapon && v.playable(h.card))
        .min_by_key(|h| v.cost(h.card).mana())
        .map(|h| Action::Play(h.id, None))
}

fn followers(v: View<'_>) -> i32 {
    v.me.board
        .iter()
        .filter(|m| m.active() && !m.silent && v.cat[m.card.def].key == "CS3_020")
        .map(|m| i32::from(m.card.attack.0))
        .sum()
}

// Bound the search to subsets of the current hand plus one power. No credit
// for future draws, random effects, or speculative removal of a guard.
struct Reach {
    action: Action,
    mana: u8,
    slots: usize,
    damage: i32,
    hero: i32,
    follow: i32,
}

fn finish(v: View<'_>, combat_only: bool) -> Option<Action> {
    let (me, enemy) = (v.me, v.enemy);
    let open = v.bypass() || enemy.guards().next().is_none();
    let swing = open
        && !me.swung
        && !me.frozen
        && !me.weapon.is_some_and(|w| v.cat[w.def].key == "END_012");
    let ready: i32 = me
        .board
        .iter()
        .filter(|m| open && m.ready() && m.can_hit_hero())
        .map(|m| {
            i32::from(m.card.attack.0) * i32::from(1 + u8::from(m.has(Tags::WINDFURY)) - m.swings)
        })
        .sum();
    let attack = if swing {
        i32::from(me.attack(v.cat).0)
    } else {
        0
    };
    let forced = if swing { followers(v) } else { 0 };
    let need = enemy.effective() - ready;
    if attack + if attack > 0 { forced } else { 0 } >= need {
        return v
            .attacks()
            .find(|a| matches!(a, Action::Attack(_, Character::Hero(_))));
    }
    if combat_only {
        return None;
    }
    let immediate = open && me.aura_count(v.cat, "JAIL_850") == 0;
    let mut parts = Vec::new();
    for h in v.hand.iter().filter(|h| v.playable(h.card)) {
        let c = h.card;
        let d = &v.cat[c.def];
        let a = i32::from(c.attack.0);
        let (mut damage, hero, follow) = match d.key.as_str() {
            "TIME_702" | "TIME_750" | "EDR_814" => (i32::from(c.spell_damage), 0, 0),
            "TIME_019" if me.aura > 0 => (3, 0, 0),
            "BE_287"
                if enemy.hp.0 <= 6 + i32::from(me.blood)
                    && enemy
                        .board
                        .iter()
                        .all(|u| !u.active() || u.hp.0 > enemy.hp.0) =>
            {
                return Some(Action::Play(h.id, None));
            }
            "BE_855" if swing => (0, a, 0),
            "JAIL_202" if swing && immediate => (0, 1, 0),
            "CS3_020" if swing && immediate => (0, 0, a),
            _ if d.kind == Kind::Weapon && me.weapon.is_none() && swing && d.key != "END_012" => {
                (0, a, 0)
            }
            _ if d.kind == Kind::Spell && !v.targeted(c) && d.profile.grade != Grade::Omitted => {
                let e = &d.profile.effect;
                if e.chance < 1. || e.delay != 0 {
                    continue;
                }
                let face = enemy.effective() <= e.damage as i32
                    || enemy
                        .board
                        .iter()
                        .all(|u| !u.visible() || u.has(Tags::ELUSIVE));
                (e.face as i32 + if face { e.damage as i32 } else { 0 }, 0, 0)
            }
            _ => (0, 0, 0),
        };
        if immediate
            && d.kind == Kind::Minion
            && c.tags.contains(Tags::CHARGE)
            && !c.tags.contains(Tags::CANT_ATTACK)
        {
            damage += a * (1 + i32::from(c.tags.contains(Tags::WINDFURY)));
        }
        if damage + hero + follow > 0 {
            parts.push(Reach {
                action: Action::Play(h.id, v.targeted(c).then_some(v.face())),
                mana: v.cost(c).mana(),
                slots: usize::from(d.kind == Kind::Minion),
                damage,
                hero,
                follow,
            });
        }
    }
    if v.can_power() {
        let (damage, hero) = match me.class {
            Class::Hunter => (2, 0),
            Class::Mage
                if enemy.effective() == 1
                    || enemy
                        .board
                        .iter()
                        .all(|u| !u.visible() || u.has(Tags::ELUSIVE) || u.hp.0 != 1) =>
            {
                (1, 0)
            }
            Class::DeathKnight if open => (1, 0),
            Class::Druid | Class::DemonHunter if swing => (0, 1),
            Class::Rogue if swing && me.weapon.is_none() => (0, 1),
            _ => (0, 0),
        };
        if damage + hero > 0 {
            parts.push(Reach {
                action: Action::Power,
                mana: v.power_cost().0,
                slots: usize::from(me.class == Class::DeathKnight),
                damage,
                hero,
                follow: 0,
            });
        }
    }
    let upper: i32 = parts.iter().map(|p| p.damage + p.hero + p.follow).sum();
    if attack + forced + upper < need {
        return None;
    }
    for mask in 1usize..(1 << parts.len()) {
        let (mut mana, mut slots, mut damage, mut hero, mut follow) = (0u16, 0, 0, attack, forced);
        for (i, p) in parts.iter().enumerate() {
            if mask & (1 << i) != 0 {
                mana += u16::from(p.mana);
                slots += p.slots;
                damage += p.damage;
                hero += p.hero;
                follow += p.follow;
            }
        }
        if mana <= u16::from(me.mana.0)
            && me.board.len() + slots <= BOARD
            && damage + hero + if hero > 0 { follow } else { 0 } >= need
        {
            return Some(parts[mask.trailing_zeros() as usize].action);
        }
    }
    None
}

fn pressure(p: &Public) -> i32 {
    p.board
        .iter()
        .filter(|u| u.active() && !u.frozen && !u.has(Tags::CANT_ATTACK))
        .map(|u| i32::from(u.card.attack.0) * (1 + i32::from(u.has(Tags::WINDFURY))))
        .sum()
}

fn fight(v: View<'_>, style: Style) -> Action {
    let danger = pressure(v.enemy) + 3 >= v.me.effective();
    let forced = followers(v);
    // Lethal and advantageous breaks were already considered.
    let keep_staff =
        v.me.weapon
            .is_some_and(|w| w.durability == 1 && v.cat[w.def].key == "TLC_EVENT_402")
            && v.me.board.iter().any(Unit::active);
    let mut best = (0, Action::End);
    for action in v.attacks() {
        let Action::Attack(from, to) = action else {
            unreachable!()
        };
        let unit = match from {
            Character::Minion(id) => v.me.unit(id),
            Character::Hero(_) if keep_staff => continue,
            Character::Hero(_) => None,
        };
        let (a, tags) = unit.map_or_else(
            || {
                (
                    v.me.attack(v.cat).0,
                    v.me.weapon.map_or(Tags::empty(), |w| w.tags),
                )
            },
            |u| (u.card.attack.0, u.card.tags),
        );
        let a = i32::from(a);
        let score = if let Character::Minion(id) = to {
            let t = v.enemy.unit(id).unwrap();
            let hit = i32::from(t.card.attack.0);
            let shield = t.has(Tags::DIVINE_SHIELD);
            let kill = !shield && (a >= t.hp.0 || tags.contains(Tags::POISONOUS));
            let loss = if let Some(u) = unit {
                let dies = !u.has(Tags::DIVINE_SHIELD)
                    && (hit >= u.hp.0 || hit > 0 && t.has(Tags::POISONOUS));
                if u.card.gift == Gift::Expire {
                    0
                } else if dies
                    && (u.has(Tags::REBORN) || (!u.silent && v.cat[u.card.def].deathrattle))
                {
                    u.threat() / 2
                } else if dies {
                    3 * u.threat() / 4
                } else {
                    2 * hit
                }
            } else {
                let heal = if tags.contains(Tags::LIFESTEAL) && !shield {
                    a.min(v.me.maximum.0 - v.me.hp.0)
                } else {
                    0
                };
                if hit >= v.me.effective() + heal {
                    continue;
                }
                hit * if v.me.effective() > 12 { 2 } else { 7 }
            };
            let value = if kill {
                t.threat() + 18 - 8 * (a - t.hp.0).clamp(0, 5)
            } else if shield {
                18 - 4 * a
            } else {
                5 * a
            };
            let guard = t.has(Tags::TAUNT) && !v.bypass();
            let rush = unit.is_some_and(|u| !u.can_hit_hero());
            let trade = value - loss
                + 24 * i32::from(rush)
                + 36 * i32::from(danger)
                + 40 * i32::from(guard)
                + 20 * i32::from(style == Style::Control);
            if guard && kill { trade.max(1) } else { trade }
        } else {
            let damage = a + if unit.is_none() { forced } else { 0 };
            match style {
                Style::Pressure if !danger => 80 + 10 * damage,
                Style::Control => 4 * damage,
                _ => {
                    10 * damage
                        + if danger {
                            0
                        } else {
                            18 + (12 - v.enemy.effective()).max(0) * 6
                        }
                }
            }
        };
        if score > best.0 {
            best = (score, action);
        }
    }
    best.1
}

fn develop(v: View<'_>, style: Style, mana: u8) -> Option<Action> {
    let me = v.me;
    let danger = pressure(v.enemy) + 3 >= me.effective();
    let mut best = (0, None);
    for &held in v.hand {
        if held.card.def == v.cat.coin || !v.playable(held.card) {
            continue;
        }
        let Some((mut score, target)) = priority(v, held, style, danger) else {
            continue;
        };
        if v.cost(held.card).mana() > mana {
            if score < 46 {
                continue;
            }
            score -= 12;
        }
        if score > best.0 {
            best = (score, Some(Action::Play(held.id, target)));
        }
    }
    if mana >= v.power_cost().0 && v.can_power() {
        let score = match me.class {
            Class::Rogue if me.weapon.is_some() => 0,
            Class::Priest if me.hp == me.maximum => 0,
            Class::Warlock
                if danger || me.effective() <= 6 || v.hand.len() >= HAND - 1 || me.fatigue > 0 =>
            {
                0
            }
            Class::DemonHunter if me.frozen || me.swung => 0,
            Class::Druid | Class::DemonHunter | Class::Rogue
                if !me.swung && !me.frozen && followers(v) > 0 =>
            {
                76
            }
            Class::Mage
                if v.enemy.board.iter().any(|u| {
                    u.visible() && u.hp.0 == 1 && u.card.attack.0 >= 3 && !u.has(Tags::ELUSIVE)
                }) =>
            {
                58
            }
            _ => 18,
        };
        if score > best.0 {
            return Some(Action::Power);
        }
    }
    best.1
}

fn aimed(v: View<'_>, h: Held, style: Style, danger: bool) -> Option<(i32, Option<Character>)> {
    let key = v.cat[h.card.def].key.as_str();
    let slots = BOARD - v.me.board.len();
    let amount = if key == "JAIL_454" {
        3 * slots.min(4) as i32
    } else {
        i32::from(h.card.spell_damage)
    };
    let kills = |u: &Unit| !u.has(Tags::DIVINE_SHIELD) && u.hp.0 <= amount;
    let target = v
        .enemy
        .board
        .iter()
        .filter(|u| v.can_target_minion(h.card, u))
        .filter(|u| v.requires_minion(h.card) || danger || kills(u) || u.has(Tags::TAUNT))
        .max_by_key(|u| {
            u.threat() + 42 * i32::from(kills(u)) - 50 * i32::from(u.has(Tags::DIVINE_SHIELD))
        })
        .map(|u| Character::Minion(u.id));
    match key {
        "JAIL_454" => (slots > 0).then_some((80, Some(target?))),
        "CATA_585" => Some((76, Some(target?))),
        "END_020" | "CORE_EX1_391" => Some((63, Some(target?))),
        "EDR_813" if target.is_some() && v.me.corpses.0 >= 2 => Some((76, target)),
        "EDR_813" => (slots > 0).then_some((50, None)),
        "EDR_814" | "TIME_750" => Some((
            if target.is_some() { 71 } else { 43 },
            target.or(Some(v.face())),
        )),
        _ => {
            let spare = v.me.mana.0 - v.cost(h.card).mana();
            let can_charge = !h.card.charged
                && v.hand.iter().any(|x| {
                    v.cat[x.card.def].kind == Kind::Minion
                        && v.playable(x.card)
                        && v.cost(x.card).mana() <= spare
                });
            if can_charge {
                return None;
            }
            if target.is_some() {
                Some((70, target))
            } else if v.enemy.effective() <= 10 || danger || style == Style::Pressure {
                Some((38, Some(v.face())))
            } else {
                None
            }
        }
    }
}

fn sweep(v: View<'_>, key: &str, danger: bool) -> Option<i32> {
    let n = match key {
        "BE_283" => i32::from(v.me.corpses.0.min(4)),
        "CATA_581" => 1 + (v.me.board.len() + v.enemy.board.len()) as i32,
        _ => 4,
    };
    let dies = |u: &Unit| match key {
        "CORE_EX1_197" => u.card.attack.0 >= 5,
        "JAIL_118" => !v.cat[u.card.def].belongs_to(Class::Paladin),
        _ => !u.has(Tags::DIVINE_SHIELD) && u.hp.0 <= n,
    };
    let losses = |p: &Public| {
        p.board
            .iter()
            .filter(|u| u.active() && dies(u))
            .map(Unit::threat)
            .sum::<i32>()
    };
    if losses(v.enemy) > losses(v.me) {
        Some(92)
    } else if key == "BE_283" && v.me.board.is_empty() && danger {
        Some(45)
    } else {
        None
    }
}

// Scores order legal plays, not position values. Avoid spending removal into
// an empty board, and account for both sides of symmetric damage.
fn priority(v: View<'_>, h: Held, style: Style, danger: bool) -> Option<(i32, Option<Character>)> {
    let (me, enemy) = (v.me, v.enemy);
    let c = h.card;
    let d = &v.cat[c.def];
    let key = d.key.as_str();
    let e = &d.profile.effect;
    if v.targeted(c) || key == "EDR_813" {
        return aimed(v, h, style, danger);
    }
    let score = match key {
        "TIME_715" if v.hand.len() == HAND => return None,
        "TIME_715" => 54,
        // Chef wants cheap setup before the jump to ten crystals.
        "BE_208" if v.hand.iter().any(|h| v.cat[h.card.def].beast) => 92,
        "BE_208" => 55,
        "TLC_EVENT_400"
            if me.turn <= 2
                || v.hand
                    .iter()
                    .any(|h| v.cat[h.card.def].beast || v.cat[h.card.def].undead) =>
        {
            86
        }
        "TLC_EVENT_400" => return None,
        "JAIL_866" if me.crystals.0 >= 10 && v.hand.len() < HAND => 82,
        "JAIL_866" if v.hand.len() <= 2 => 58,
        "JAIL_866" => return None,
        "CATA_136" if me.turn < 4 => return None,
        "CATA_136" => 26,
        "TIME_701" => 42,
        "CATA_130" if me.mana.0 > 1 => 77,
        "EDR_849" if me.mana.0 > 1 => 75,
        "JAIL_507" if me.board.len() < BOARD - 1 => 66,
        "BE_855" if !me.swung && !me.frozen => 60 + i32::from(c.attack.0),
        "JAIL_202" if !me.swung && !me.frozen => 61,
        "TLC_603"
            if v.hand.len() == HAND
                || (me.mana.0 == 1 && enemy.class == Class::DeathKnight && me.board.len() >= 3) =>
        {
            return None;
        }
        "JAIL_EVENT_100" | "CORE_EDR_004_2026" => 68,
        // Spend a necessary spell before locking the hand to minions.
        "BE_EVENT_100" if v.hand.len() < HAND => 78,
        "TLC_255" if enemy.crystals.0 > me.crystals.0 => 71,
        "TLC_255" if !danger && me.turn <= 6 => return None,
        "BE_287" if !enemy.board.is_empty() => 85,
        "TIME_618" if !me.husk && me.corpses.0 > 0 => 68,
        "CORE_RLK_087" if enemy.board.iter().any(Unit::active) => 72,
        "EDR_817" if v.hand.len() < HAND => 65,
        "EDR_810" if me.board.len() < BOARD - 1 => 61,
        "BE_283" | "CATA_308" | "CATA_581" | "JAIL_118" | "CORE_EX1_197" => sweep(v, key, danger)?,
        "CORE_GIL_623" if c.health.0 <= v.enemy_cards as i32 => return None,
        _ => {
            if d.kind == Kind::Weapon && me.weapon.is_some() {
                return None;
            }
            if d.kind == Kind::Spell {
                if matches!(d.profile.grade, Grade::Omitted | Grade::Base) {
                    return None;
                }
                if e.sweep > 0. && pressure(enemy) <= pressure(me) {
                    return None;
                }
                if enemy.board.is_empty()
                    && e.kill + e.hit + e.freeze + e.area + e.silence > 0.
                    && e.damage + e.face + e.draw == 0.
                {
                    return None;
                }
                if me.board.is_empty()
                    && (e.buff != [0.; 2] || e.team != [0.; 2] || !e.grant.is_empty())
                    && e.body.is_none()
                {
                    return None;
                }
                if e.mana > 0. && e.delay == 0 && e.draw == 0. {
                    return None;
                }
                if e.heal > 0.
                    && me.hp == me.maximum
                    && e.armor + e.draw + e.damage + e.hit == 0.
                    && e.body.is_none()
                {
                    return None;
                }
            }
            if e.area + e.sweep > 0. && pressure(enemy) >= 5 {
                88
            } else if d.quest {
                80
            } else {
                let defense = danger || style == Style::Control;
                let tempo = c.tags.intersects(Tags::RUSH | Tags::TAUNT) || e.kill + e.hit > 0.;
                36 + 3 * i32::from(d.cost)
                    + (i32::from(c.attack.0) + c.health.0).clamp(0, 24) / 2
                    + 12 * i32::from(defense && tempo)
                    + 12 * i32::from(me.turn <= 5 && e.ramp > 0.)
            }
        }
    };
    Some((score, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::state::{Attack, Card, HandId, Mana, Side, UnitId, Weapon};
    use serde_json::{from_value, json};

    fn catalog() -> Catalog {
        let cards = from_value(json!([
            {"id":"A","type":"MINION","cost":1,"attack":2,"health":2,"races":["BEAST"]},
            {"id":"B","type":"MINION","cost":3,"attack":5,"health":4},
            {"id":"PING","type":"SPELL","cost":2},
            {"id":"BLANK","type":"SPELL","cost":1},
            {"id":"CLEAR","type":"SPELL","cost":5},
            {"id":"TLC_EVENT_402","type":"WEAPON"},
            {"id":"REPLACE","type":"WEAPON","cost":1,"attack":3,"durability":2},
            {"id":"CS3_020","type":"MINION","cost":4,"attack":6,"health":5},
            {"id":"TIME_702","type":"SPELL","cost":2},
            {"id":"EDR_814","type":"SPELL","cost":2},
            {"id":"EDR_813","type":"SPELL","cost":1},
            {"id":"JAIL_454","type":"SPELL","cost":4},
            {"id":"BE_EVENT_100","type":"SPELL","cost":5},
            {"id":"BE_208","type":"SPELL","cost":2},
            {"id":"JAIL_866","type":"SPELL","cost":3},
            {"id":"BE_283","type":"MINION","cost":4,"attack":3,"health":3}
        ]))
        .unwrap();
        let profiles = from_value(json!({
            "PING":{"grade":"direct","face":4},
            "CLEAR":{"grade":"estimate","area":4}
        }))
        .unwrap();
        Catalog::from_records(cards, vec![], profiles, &[]).unwrap()
    }

    fn unit(cat: &Catalog, id: u32, attack: u16, hp: i32, tags: Tags) -> Unit {
        Unit::new(UnitId(id), Card::token(cat, attack, hp, tags))
    }

    // The test fixture contains no deck, enemy hand, random stream or engine.
    fn decide(
        cat: &Catalog,
        me: &Public,
        enemy: &Public,
        keys: &[&str],
        style: Style,
        combat: bool,
    ) -> Action {
        let hand: Vec<_> = keys
            .iter()
            .enumerate()
            .map(|(i, k)| Held {
                id: HandId(i as u32),
                card: Card::printed(cat, cat.resolve(k).unwrap()),
            })
            .collect();
        let v = View {
            cat,
            side: Side::Them,
            me,
            enemy,
            hand: &hand,
            enemy_cards: 3,
            deaths: 0,
            cap: Mana(10),
        };
        let a = choose(v, style, combat);
        v.validate(a).unwrap();
        assert_eq!(choose(v, style, combat), a);
        a
    }

    #[test]
    fn break_staff_by_replacement_or_a_safe_last_swing() {
        let cat = catalog();
        let mut me = Public::new(Class::DeathKnight);
        let mut enemy = Public::new(Class::Mage);
        me.mana = Mana(1);
        me.weapon = Some(Weapon {
            def: cat.resolve("TLC_EVENT_402").unwrap(),
            attack: Attack(1),
            durability: 2,
            tags: Tags::empty(),
        });
        enemy.board.push(unit(&cat, 1, 6, 6, Tags::TAUNT));
        let pick = |me: &Public, combat| {
            decide(&cat, me, &enemy, &["A", "REPLACE"], Style::Balanced, combat)
        };
        assert_eq!(pick(&me, false), Action::Play(HandId(1), None));
        me.weapon.as_mut().unwrap().durability = 1;
        assert_eq!(
            pick(&me, false),
            Action::Attack(Character::Hero(Side::Them), Character::Minion(UnitId(1)))
        );
        me.hp.0 = 6;
        assert_eq!(pick(&me, true), Action::End);
        assert_eq!(pick(&me, false), Action::Play(HandId(1), None));
        me.hp.0 = 30;
        me.board.push(unit(&cat, 2, 10, 10, Tags::empty()));
        assert_eq!(pick(&me, true), Action::End);
        assert_eq!(pick(&me, false), Action::Play(HandId(0), None));
    }

    #[test]
    fn forced_attack_lethal_and_combat_only() {
        let cat = catalog();
        let mut me = Public::new(Class::Druid);
        let mut enemy = Public::new(Class::Warrior);
        me.mana = Mana(2);
        me.board.push(Unit::new(
            UnitId(1),
            Card::printed(&cat, cat.resolve("CS3_020").unwrap()),
        ));
        enemy.hp.0 = 7;
        let pick = |me: &Public, combat| decide(&cat, me, &enemy, &["A"], Style::Balanced, combat);
        assert_eq!(pick(&me, true), Action::End);
        assert_eq!(pick(&me, false), Action::Power);
        me.bonus = 1;
        assert_eq!(
            pick(&me, true),
            Action::Attack(Character::Hero(Side::Them), Character::Hero(Side::Us))
        );
        me.board[0].silent = true;
        assert_eq!(pick(&me, false), Action::Play(HandId(0), None));
    }

    #[test]
    fn coin_only_when_useful_and_minion_lock_applies() {
        let cat = catalog();
        let mut me = Public::new(Class::Druid);
        let mut enemy = Public::new(Class::Hunter);
        me.mana = Mana(1);
        let pick = |me: &Public, enemy: &Public, keys: &[&str]| {
            decide(&cat, me, enemy, keys, Style::Balanced, false)
        };
        assert_eq!(pick(&me, &enemy, &["_coin", "BLANK"]), Action::End);
        assert_eq!(
            pick(&me, &enemy, &["_coin", "BE_208", "A"]),
            Action::Play(HandId(0), None)
        );
        enemy.hp.0 = 4;
        assert_eq!(
            pick(&me, &enemy, &["_coin", "PING", "A"]),
            Action::Play(HandId(0), None)
        );
        me.minions_only = true;
        assert_eq!(pick(&me, &enemy, &["_coin", "PING", "B"]), Action::End);
        me.mana = Mana(3);
        assert_eq!(
            pick(&me, &enemy, &["_coin", "PING", "B"]),
            Action::Play(HandId(2), None)
        );
        me.minions_only = false;
        assert_eq!(
            pick(&me, &enemy, &["B", "PING"]),
            Action::Play(HandId(1), None)
        );
    }

    #[test]
    fn targeting_and_direct_damage_around_a_guard() {
        let cat = catalog();
        let mut me = Public::new(Class::DeathKnight);
        let mut enemy = Public::new(Class::Shaman);
        me.mana = Mana(4);
        me.corpses.0 = 2;
        enemy.board.push(unit(&cat, 1, 7, 2, Tags::ELUSIVE));
        enemy.board.push(unit(&cat, 2, 6, 2, Tags::STEALTH));
        enemy.board.push(unit(&cat, 3, 3, 2, Tags::TAUNT));
        for key in ["TIME_702", "EDR_813", "EDR_814", "JAIL_454"] {
            assert_eq!(
                decide(&cat, &me, &enemy, &[key], Style::Balanced, false),
                Action::Play(HandId(0), Some(Character::Minion(UnitId(3))))
            );
        }
        me.corpses.0 = 1;
        assert_eq!(
            decide(&cat, &me, &enemy, &["EDR_813"], Style::Balanced, false),
            Action::Play(HandId(0), None)
        );
        enemy.hp.0 = 5;
        assert_eq!(
            decide(
                &cat,
                &me,
                &enemy,
                &["TIME_702", "EDR_814"],
                Style::Control,
                false
            ),
            Action::Play(HandId(0), Some(Character::Hero(Side::Us)))
        );
    }

    #[test]
    fn a_trade_can_be_optional_but_hero_suicide_is_never_required() {
        let cat = catalog();
        let mut me = Public::new(Class::Rogue);
        let mut enemy = Public::new(Class::Mage);
        me.board.push(unit(&cat, 1, 3, 5, Tags::CHARGE));
        enemy.board.push(unit(&cat, 2, 3, 2, Tags::empty()));
        let combat = |me: &Public, enemy: &Public, style| decide(&cat, me, enemy, &[], style, true);
        let from = Character::Minion(UnitId(1));
        let trade = Action::Attack(from, Character::Minion(UnitId(2)));
        assert_eq!(
            combat(&me, &enemy, Style::Pressure),
            Action::Attack(from, Character::Hero(Side::Us))
        );
        assert_eq!(combat(&me, &enemy, Style::Control), trade);
        enemy.board[0].card.tags |= Tags::TAUNT;
        assert_eq!(combat(&me, &enemy, Style::Pressure), trade);
        me.board.clear();
        me.bonus = 4;
        me.hp.0 = 3;
        assert_eq!(combat(&me, &enemy, Style::Control), Action::End);
    }

    #[test]
    fn wait_for_crystals_and_weigh_symmetric_removal() {
        let cat = catalog();
        let mut me = Public::new(Class::Druid);
        let mut enemy = Public::new(Class::DeathKnight);
        me.mana = Mana(5);
        me.crystals = Mana(5);
        let pick = |me: &Public, enemy: &Public, keys: &[&str]| {
            decide(&cat, me, enemy, keys, Style::Balanced, false)
        };
        let recipe = ["JAIL_866", "A", "B"];
        assert_eq!(pick(&me, &enemy, &recipe), Action::Play(HandId(2), None));
        me.crystals = Mana(10);
        assert_eq!(pick(&me, &enemy, &recipe), Action::Play(HandId(0), None));
        me.class = Class::DeathKnight;
        me.corpses.0 = 4;
        enemy.board.push(unit(&cat, 1, 6, 4, Tags::empty()));
        assert_eq!(
            pick(&me, &enemy, &["BE_EVENT_100", "CLEAR"]),
            Action::Play(HandId(1), None)
        );
        assert_eq!(
            pick(&me, &enemy, &["A", "BE_283"]),
            Action::Play(HandId(1), None)
        );
        me.board.push(unit(&cat, 2, 7, 4, Tags::empty()));
        assert_eq!(
            pick(&me, &enemy, &["A", "BE_283"]),
            Action::Play(HandId(0), None)
        );
    }
}
