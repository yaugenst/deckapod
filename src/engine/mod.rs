//! Action validation happens before any mutation or RNG consumption. All
//! continuations, including user-entered lines, use this same resolver.
mod choices;
mod combat;
mod effects;
mod profiles;
#[cfg(test)]
mod tests;

use crate::catalog::{CardId, Catalog, Class, Effect, Kind, Tags};
use crate::state::*;
use crate::view::{Cost, View};
use anyhow::{Result, ensure};
use rand::{Rng, SeedableRng, rngs::StdRng, seq::IndexedRandom};
use serde::Serialize;
use serde_json::{Value, json};
use std::ops::{Index, IndexMut};

#[derive(Clone, Debug)]
pub struct Player {
    pub public: Public,
    pub hand: Vec<Held>,
    // Deck top is always the last element, including on the opponent's side.
    pub deck: Vec<Card>,
    pub hundred: bool,
}

impl Player {
    fn new(class: Class) -> Self {
        Self {
            public: Public::new(class),
            hand: Vec::with_capacity(HAND),
            deck: vec![],
            hundred: false,
        }
    }
}

/// A trace deliberately omits private draws and generated cards in hand.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Start {
        side: Side,
        turn: u16,
    },
    Play {
        side: Side,
        card: String,
    },
    Summon {
        side: Side,
        unit: UnitId,
        card: String,
        attack: Attack,
        health: Health,
    },
    Power {
        side: Side,
    },
    Strike {
        attacker: Character,
        target: Character,
        attack: Attack,
        forced: bool,
    },
    Hit {
        target: Character,
        amount: Damage,
        remaining: Health,
    },
    Steal {
        target: Character,
        amount: u16,
    },
    Break {
        side: Side,
    },
    Death {
        unit: UnitId,
    },
    Reborn {
        old: UnitId,
        new: UnitId,
    },
    Revive {
        side: Side,
        spent: Corpses,
        remaining: Health,
    },
    End {
        side: Side,
    },
    /// The visible table after an action, for stepping through one game.
    Table {
        players: Value,
        hand: Vec<String>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Fidelity {
    Estimated,
    Omitted,
}

#[derive(Clone)]
pub struct World<'a> {
    pub cat: &'a Catalog,
    pub pools: &'a choices::Pools,
    pub players: [Player; 2],
    pub side: Side,
    pub cap: Mana,
    pub deaths: u16,
    pub outcome: Outcome,
    pub trace: Option<Vec<Event>>,
    /// Record the table after every action as well as the events.
    pub frames: bool,
    pub gaps: Vec<(CardId, Fidelity)>,
    pub replies: Vec<CardId>,
    pub record_replies: bool,
    next: u32,
    rng: StdRng,
    delayed: Vec<(Side, u16, CardId, &'a Effect)>,
}

pub use choices::Pools;
pub use effects::SCRIPTED;
impl Index<Side> for World<'_> {
    type Output = Public;
    fn index(&self, side: Side) -> &Public {
        &self.players[side as usize].public
    }
}
impl IndexMut<Side> for World<'_> {
    fn index_mut(&mut self, side: Side) -> &mut Public {
        &mut self.players[side as usize].public
    }
}

impl<'a> World<'a> {
    pub fn new(cat: &'a Catalog, pools: &'a Pools, classes: [Class; 2], seed: u64) -> Self {
        Self {
            cat,
            pools,
            players: classes.map(Player::new),
            side: Side::Us,
            cap: Mana(10),
            deaths: 0,
            outcome: Outcome::Open,
            next: 0,
            rng: StdRng::seed_from_u64(seed),
            trace: None,
            frames: false,
            gaps: vec![],
            delayed: vec![],
            replies: vec![],
            record_replies: false,
        }
    }

    pub fn starting_deck(&mut self, s: Side, ids: &[CardId]) {
        let cat = self.cat;
        let has = |key: &str| ids.iter().any(|&id| cat[id].key == key);
        self[s].chef = has("JAIL_860") && ids.iter().all(|&id| cat[id].cost <= 3);
        self[s].zee = has("JAIL_800") && ids.iter().all(|&id| cat[id].kind != Kind::Spell);
        self[s].mug = has("JAIL_800")
            && ids
                .iter()
                .all(|&id| cat[id].kind != Kind::Minion || cat[id].key == "JAIL_800");
        self.players[s as usize].hundred = ids
            .iter()
            .filter(|&&id| cat[id].kind == Kind::Minion)
            .map(|&id| u32::from(cat[id].cost))
            .sum::<u32>()
            == 100;
    }

    pub fn view(&self) -> View<'_> {
        let s = self.side;
        View {
            cat: self.cat,
            side: s,
            me: &self[s],
            enemy: &self[s.other()],
            hand: &self.players[s as usize].hand,
            enemy_cards: self.players[s.other() as usize].hand.len(),
            deaths: self.deaths,
            cap: self.cap,
        }
    }

    fn emit(&mut self, event: Event) {
        if let Some(log) = &mut self.trace {
            log.push(event);
        }
    }

    /// Both sides of the table. Only our own hand is ever listed by card.
    pub(crate) fn snapshot(&self) -> Value {
        let players = BOTH.map(|s| {
            let p = &self[s];
            let board: Vec<_> = p
                .board
                .iter()
                .map(|u| {
                    json!({
                        "id":u.id,"card":self.cat[u.card.def].key,"attack":u.card.attack,"hp":u.hp,
                        "health":u.card.health,"frozen":u.frozen,"dormant":u.dormant,"silent":u.silent,
                        "tags":u.card.tags.iter_names().map(|(name,_)|name).collect::<Vec<_>>()
                    })
                })
                .collect();
            let weapon = p.weapon.map(|w| {
                json!({"card":self.cat[w.def].key,"attack":w.attack,"durability":w.durability})
            });
            json!({"side":s,"hp":p.hp,"armor":p.armor,"corpses":p.corpses,"husk":p.husk,
                "mana":p.mana,"crystals":p.crystals,"attack":p.attack(self.cat),"weapon":weapon,
                "hand":self.players[s as usize].hand.len(),"board":board})
        });
        json!(players)
    }

    pub(crate) fn frame(&mut self) {
        if self.frames {
            let players = self.snapshot();
            let hand = self.players[Side::Us as usize]
                .hand
                .iter()
                .map(|h| self.cat[h.card.def].key.clone())
                .collect();
            self.emit(Event::Table { players, hand });
        }
    }

    pub(crate) fn gap(&mut self, k: CardId, fidelity: Fidelity) {
        if !self.gaps.contains(&(k, fidelity)) {
            self.gaps.push((k, fidelity));
        }
    }

    pub fn seed(&mut self, seed: u64) {
        self.rng = StdRng::seed_from_u64(seed);
    }

    pub fn receive(&mut self, s: Side, card: Card) -> Option<HandId> {
        let hand = &mut self.players[s as usize].hand;
        if hand.len() >= HAND {
            return None;
        }
        self.next += 1;
        let id = HandId(self.next);
        hand.push(Held { id, card });
        Some(id)
    }

    fn draw_if(&mut self, s: Side, pred: impl Fn(Card) -> bool) -> Option<HandId> {
        let deck = &mut self.players[s as usize].deck;
        let i = deck.iter().rposition(|c| pred(*c))?;
        let c = deck.remove(i);
        self.receive(s, c)
    }

    fn draw_minion(&mut self, s: Side) -> Option<HandId> {
        let cat = self.cat;
        self.draw_if(s, |c| cat[c.def].kind == Kind::Minion)
    }

    fn draw(&mut self, s: Side) -> Option<HandId> {
        if let Some(c) = self.players[s as usize].deck.pop() {
            self.receive(s, c)
        } else {
            self[s].fatigue += 1;
            self.deal(
                s,
                Character::Hero(s),
                Damage(self[s].fatigue),
                Tags::empty(),
            );
            None
        }
    }

    pub fn summon(&mut self, s: Side, card: Card) -> Option<UnitId> {
        if self[s].board.len() >= BOARD {
            return None;
        }
        self.next += 1;
        let id = UnitId(self.next);
        self[s].board.push(Unit::new(id, card));
        if self.trace.is_some() {
            self.emit(Event::Summon {
                side: s,
                unit: id,
                card: self.cat[card.def].key.clone(),
                attack: card.attack,
                health: card.health,
            });
        }
        Some(id)
    }

    fn pay(&mut self, s: Side, cost: Cost) {
        match cost {
            Cost::Mana(n) => {
                self[s].mana.0 -= n.0;
                if n.0 > 0 && self[s].mana.0 == 0 {
                    let cat = self.cat;
                    // Spending occurs before a newly played body enters play.
                    for u in &mut self[s].board {
                        if u.active() && !u.silent && cat[u.card.def].key == "CATA_130" {
                            u.buff(1, 1);
                        }
                    }
                }
            }
            Cost::Blood(n) => self[s].hp.0 -= i32::from(n),
            Cost::Armor(n) => self[s].armor.0 -= u16::from(n),
            Cost::Corpses(n) => self[s].corpses.0 -= u16::from(n),
        }
    }

    pub fn apply(&mut self, action: Action) -> Result<()> {
        ensure!(self.outcome == Outcome::Open, "The position is terminal");
        self.view().validate(action)?;
        let s = self.side;
        match action {
            Action::Play(id, target) => {
                let hand = &mut self.players[s as usize].hand;
                let c = hand
                    .remove(hand.iter().position(|h| h.id == id).unwrap())
                    .card;
                let payment = self.view().cost(c);
                self.pay(s, payment);
                if self.trace.is_some() {
                    self.emit(Event::Play {
                        side: s,
                        card: self.cat[c.def].key.clone(),
                    });
                }
                if self.record_replies && !self.replies.contains(&c.def) {
                    self.replies.push(c.def);
                }
                self.play(s, c, target);
            }
            Action::Attack(from, to) => self.strike(s, from, to, false),
            Action::Power => {
                self.pay(s, Cost::Mana(self.view().power_cost()));
                self[s].powered = true;
                self.emit(Event::Power { side: s });
                self.power(s);
                let cat = self.cat;
                for u in &mut self[s].board {
                    if u.active() && !u.silent && cat[u.card.def].key == "EDR_470" {
                        u.buff(0, 2);
                    }
                }
            }
            Action::End => {
                self.end(s);
                self.emit(Event::End { side: s });
            }
        }
        // A whole attack (including forced follow-ups) resolves before this.
        self.settle(s);
        self.frame();
        if action == Action::End {
            self.side = s.other();
        }
        Ok(())
    }

    pub fn begin(&mut self) {
        let s = self.side;
        self.deaths = 0;
        let cap = self.cap.0;
        let p = &mut self[s];
        p.turn += 1;
        p.crystals.0 = if p.chef && p.turn == 6 {
            10.min(cap)
        } else {
            (p.crystals.0 + 1).min(cap)
        };
        p.mana = Mana(p.crystals.0.saturating_sub(p.locked));
        p.locked = 0;
        p.bonus = 0;
        p.swung = false;
        p.powered = false;
        p.healed = false;
        p.minions_only = false;
        p.played_minion = false;
        p.kindred = p.beast;
        p.beast = false;
        p.aura = p.aura.saturating_sub(1);
        for u in &mut p.board {
            u.fresh = false;
            u.swings = 0;
            u.dormant = u.dormant.saturating_sub(1);
        }
        let turn = p.turn;
        self.emit(Event::Start { side: s, turn });
        while let Some(i) = self
            .delayed
            .iter()
            .position(|&(who, when, _, _)| who == s && when <= turn)
        {
            let (_, _, k, e) = self.delayed.remove(i);
            self.effect(s, k, None, e, None, true);
        }
        self.draw(s);
        self.settle(s);
        self.frame();
    }

    fn power(&mut self, s: Side) {
        let t = s.other();
        match self[s].class {
            Class::Druid => {
                self[s].bonus += 1;
                self[s].gain_armor(1);
            }
            Class::Warrior => self[s].gain_armor(2),
            Class::DemonHunter => self[s].bonus += 1,
            Class::Hunter => self.deal(s, Character::Hero(t), Damage(2), Tags::empty()),
            Class::Warlock => {
                self.deal(s, Character::Hero(s), Damage(2), Tags::empty());
                self.draw(s);
            }
            Class::Priest => self[s].heal(2),
            Class::Mage => {
                let target = self[t]
                    .board
                    .iter()
                    .filter(|u| u.visible() && !u.has(Tags::ELUSIVE) && u.hp.0 == 1)
                    .max_by_key(|u| u.card.attack.0)
                    .map(|u| Character::Minion(u.id))
                    .filter(|_| self[t].effective() > 1)
                    .unwrap_or(Character::Hero(t));
                self.deal(s, target, Damage(1), Tags::empty());
            }
            Class::Rogue => {
                self.break_weapon(s);
                self[s].weapon = Some(Weapon {
                    def: self.cat.token,
                    attack: Attack(1),
                    durability: 2,
                    tags: Tags::empty(),
                });
            }
            Class::Paladin | Class::Shaman | Class::DeathKnight => {
                let mut c = Card::token(self.cat, 1, 1, Tags::empty());
                if self[s].class == Class::DeathKnight {
                    c.gift = Gift::Expire;
                    c.tags.insert(Tags::CHARGE);
                }
                if self[s].class == Class::Shaman && self.rng.random_range(0..4) != 0 {
                    c.attack = Attack(0);
                    c.health = Health(2);
                    if self.rng.random_range(0..3) == 0 {
                        c.tags.insert(Tags::TAUNT);
                    }
                }
                self.summon(s, c);
            }
        }
    }
}
