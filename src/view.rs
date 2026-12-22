//! An acting policy never receives a deck, an opponent hand or a random stream.
//! Manual sequences, the policy and the menu all use these legality checks.
use crate::catalog::{Aim, Class, Definitions, Kind, Resource, Tags};
use crate::state::*;
use anyhow::{Result, bail, ensure};

#[derive(Copy, Clone)]
pub struct View<'a> {
    pub cat: &'a Definitions,
    pub side: Side,
    pub me: &'a Public,
    pub enemy: &'a Public,
    pub hand: &'a [Held],
    pub enemy_cards: usize,
    pub deaths: u16,
    pub cap: Mana,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cost {
    Mana(Mana),
    #[serde(rename = "health")]
    Blood(u8),
    Armor(u8),
    Corpses(u8),
}

impl Cost {
    pub fn mana(self) -> u8 {
        if let Self::Mana(m) = self { m.0 } else { 0 }
    }
    fn affordable(self, p: &Public) -> bool {
        match self {
            Self::Mana(amount) => p.mana.0 >= amount.0,
            Self::Blood(n) => p.hp.0 > i32::from(n),
            Self::Armor(n) => p.armor.0 >= u16::from(n),
            Self::Corpses(n) => p.corpses.0 >= u16::from(n),
        }
    }
}

impl View<'_> {
    pub fn cost(&self, c: Card) -> Cost {
        let def = &self.cat[c.def];
        let mut n = c.cost.0;
        if c.fixed_cost {
            return Cost::Mana(c.cost);
        }
        match def.resource {
            Resource::Health => return Cost::Blood(n),
            Resource::Armor => return Cost::Armor(n),
            Resource::Corpses => return Cost::Corpses(n),
            Resource::Mana => (),
        }
        let discount = match def.key.as_str() {
            "CORE_ETC_523" if self.me.healed => return Cost::Blood(n),
            "CORE_ETC_523" => 0,
            "BE_733" | "TIME_715" => self.enemy.board.len() as u8,
            "END_004" => self.deaths.min(255) as u8,
            "CATA_308" => {
                if self.me.board.iter().any(|u| self.cat[u.card.def].elite)
                    || self.me.weapon.is_some_and(|w| self.cat[w.def].elite)
                {
                    n.saturating_sub(1)
                } else {
                    0
                }
            }
            _ => def.profile.effect.discount.round() as u8,
        };
        n = n.saturating_sub(discount);
        if self.me.mug && self.me.turn >= 3 && !self.me.played_minion && def.kind == Kind::Minion {
            n = n.saturating_sub(2);
        }
        if def.kind == Kind::Spell && self.me.tax > 0 {
            n = n.saturating_add(1);
        }
        Cost::Mana(Mana(n))
    }
    pub fn power_cost(&self) -> Mana {
        Mana(if self.me.class == Class::DemonHunter {
            1
        } else {
            2
        })
    }
    pub fn face(&self) -> Character {
        Character::Hero(self.side.other())
    }
    pub fn hero(&self) -> Character {
        Character::Hero(self.side)
    }
    pub fn bypass(&self) -> bool {
        self.me.aura_count(self.cat, "CORE_BT_187") > 0
    }
    pub fn exposed(&self, t: Character) -> bool {
        match t {
            Character::Hero(s) => s == self.side.other(),
            Character::Minion(id) => self.enemy.unit(id).is_some_and(Unit::visible),
        }
    }
    pub fn playable(&self, c: Card) -> bool {
        let d = &self.cat[c.def];
        self.cost(c).affordable(self.me)
            && (!self.me.minions_only || d.kind == Kind::Minion)
            && (d.kind != Kind::Minion || self.me.board.len() < BOARD)
            && (d.key != "TLC_EVENT_400" || self.me.storm.is_none())
            && (!self.requires_minion(c)
                || self
                    .enemy
                    .board
                    .iter()
                    .any(|u| self.can_target_minion(c, u)))
            && (c.def != self.cat.coin || self.me.mana.0 < self.cap.0)
    }
    pub fn targeted(&self, c: Card) -> bool {
        self.requires_minion(c)
            || matches!(
                self.cat[c.def].key.as_str(),
                "TIME_702" | "EDR_814" | "TIME_750"
            )
    }
    pub fn requires_minion(&self, c: Card) -> bool {
        matches!(
            self.cat[c.def].key.as_str(),
            "JAIL_454" | "CATA_585" | "END_020" | "CORE_EX1_391"
        )
    }
    pub fn can_target_minion(&self, c: Card, u: &Unit) -> bool {
        u.visible()
            && !u.has(Tags::ELUSIVE)
            && (self.cat[c.def].key != "CATA_585" || u.hp.0 < u.card.health.0)
    }
    pub fn legal_attack(&self, from: Character, to: Character) -> bool {
        if !self.exposed(to) {
            return false;
        }
        if !self.bypass()
            && self.enemy.guards().next().is_some()
            && !matches!(to, Character::Minion(id) if self.enemy.unit(id).is_some_and(|u|u.has(Tags::TAUNT)))
        {
            return false;
        }
        match from {
            Character::Hero(s) => {
                s == self.side
                    && self.me.attack(self.cat).0 > 0
                    && !(to == self.face()
                        && self
                            .me
                            .weapon
                            .is_some_and(|w| self.cat[w.def].key == "END_012"))
            }
            Character::Minion(id) => self
                .me
                .unit(id)
                .is_some_and(|u| u.ready() && (to != self.face() || u.can_hit_hero())),
        }
    }
    pub fn can_power(&self) -> bool {
        !self.me.powered
            && !self.me.zee
            && !self.me.mug
            && self.me.mana.0 >= self.power_cost().0
            && (self.me.board.len() < BOARD
                || !matches!(
                    self.me.class,
                    Class::DeathKnight | Class::Shaman | Class::Paladin
                ))
    }

    pub fn validate(&self, a: Action) -> Result<()> {
        match a {
            Action::Play(id, target) => {
                let Some(h) = self.hand.iter().find(|h| h.id == id) else {
                    bail!("Original card has left the hand")
                };
                ensure!(
                    self.playable(h.card),
                    "{} is unavailable or unaffordable",
                    self.cat[h.card.def].name
                );
                let d = &self.cat[h.card.def];
                let (key, aim) = (d.key.as_str(), d.profile.aim);
                ensure!(
                    self.targeted(h.card) == target.is_some() || key == "EDR_813" || aim.is_some(),
                    "Check the target for {}",
                    self.cat[h.card.def].name
                );
                if let Some(t) = target {
                    if self.requires_minion(h.card) || key == "EDR_813" || aim == Some(Aim::Minion)
                    {
                        ensure!(
                            matches!(t, Character::Minion(_)),
                            "A minion target is required"
                        );
                        ensure!(
                            key != "EDR_813" || self.me.corpses.0 >= 2,
                            "Requires two corpses"
                        );
                    }
                    ensure!(self.exposed(t), "Target is hidden, missing or dormant");
                    // Only spells respect Elusive.
                    if let Character::Minion(i) = t
                        && (aim.is_none() || d.kind == Kind::Spell)
                    {
                        ensure!(
                            self.can_target_minion(h.card, self.enemy.unit(i).unwrap()),
                            "Elusive or ineligible target"
                        );
                    }
                }
            }
            Action::Attack(from, to) => ensure!(
                self.legal_attack(from, to),
                "Illegal attack. Check readiness, target, Rush and Taunt"
            ),
            Action::Power => ensure!(self.can_power(), "Hero power unavailable"),
            Action::End => (),
        }
        Ok(())
    }

    pub fn attacks(&self) -> impl Iterator<Item = Action> + '_ {
        let targets = self
            .enemy
            .board
            .iter()
            .filter(|u| u.visible())
            .map(|u| Character::Minion(u.id))
            .chain(std::iter::once(self.face()));
        self.me
            .board
            .iter()
            .filter(|u| u.ready())
            .map(|u| Character::Minion(u.id))
            .chain(std::iter::once(self.hero()).filter(|_| self.me.attack(self.cat).0 > 0))
            .flat_map(move |a| {
                targets
                    .clone()
                    .filter_map(move |b| self.legal_attack(a, b).then_some(Action::Attack(a, b)))
            })
    }
}
