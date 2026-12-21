//! A definition, an instance in hand and a body on the board are different things.
//! Only the last two have identity. Moving zones creates a fresh identity.
use crate::catalog::{CardId, Class, Definitions, Tags};
use serde::Serialize;

pub const BOARD: usize = 7;
pub const HAND: usize = 10;
pub const BOTH: [Side; 2] = [Side::Us, Side::Them];

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Us,
    Them,
}
impl Side {
    pub fn other(self) -> Self {
        match self {
            Self::Us => Self::Them,
            Self::Them => Self::Us,
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct HandId(pub u32);
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct UnitId(pub u32);
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Mana(pub u8);
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Attack(pub u16);
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Damage(pub u16);
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Health(pub i32);
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Armor(pub u16);
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Corpses(pub u16);

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Character {
    Hero(Side),
    Minion(UnitId),
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Action {
    Play(HandId, Option<Character>),
    Attack(Character, Character),
    Power,
    End,
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Gift {
    #[default]
    None,
    Double,
    Copy,
    Draw,
    Return,
    Top,
    Leech,
    Expire,
}

/// Card stats include in-hand enchantments. Current damage belongs to the unit.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Card {
    pub def: CardId,
    pub attack: Attack,
    pub health: Health,
    pub cost: Mana,
    pub tags: Tags,
    pub gift: Gift,
    pub fused: bool,
    pub charged: bool,
    pub fixed_cost: bool,
    /// Direct targeted damage. A returned spell can carry less than printed.
    pub spell_damage: u8,
}

impl Card {
    pub fn printed(cat: &Definitions, def: CardId) -> Self {
        let c = &cat[def];
        let spell_damage = match c.key.as_str() {
            "CATA_585" => 8,
            "EDR_813" => 4,
            "TIME_702" | "TIME_750" => 3,
            "EDR_814" | "CORE_EX1_391" => 2,
            "END_020" => 1,
            _ => 0,
        };
        Self {
            def,
            spell_damage,
            attack: Attack(c.attack.max(0) as u16),
            health: Health(i32::from(c.health)),
            cost: Mana(c.cost),
            tags: c.tags,
            gift: Gift::None,
            fused: false,
            charged: false,
            fixed_cost: false,
        }
    }

    pub fn token(cat: &Definitions, attack: u16, health: i32, tags: Tags) -> Self {
        Self {
            attack: Attack(attack),
            health: Health(health),
            tags,
            ..Self::printed(cat, cat.token)
        }
    }

    pub fn buff(&mut self, a: i16, h: i32) {
        self.attack.0 = self.attack.0.saturating_add_signed(a);
        self.health.0 += h;
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Held {
    pub id: HandId,
    pub card: Card,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Unit {
    pub id: UnitId,
    pub card: Card,
    pub hp: Health,
    pub fresh: bool,
    pub swings: u8,
    pub dormant: u8,
    pub frozen: bool,
    pub silent: bool,
    pub linked: Option<HandId>,
}

impl Unit {
    pub fn new(id: UnitId, card: Card) -> Self {
        Self {
            id,
            card,
            hp: card.health,
            fresh: true,
            swings: 0,
            dormant: 0,
            frozen: false,
            silent: false,
            linked: None,
        }
    }
    pub fn active(&self) -> bool {
        self.dormant == 0 && self.hp.0 > 0
    }
    pub fn visible(&self) -> bool {
        self.active() && !self.has(Tags::STEALTH)
    }
    pub fn has(&self, tags: Tags) -> bool {
        self.card.tags.contains(tags)
    }
    pub fn threat(&self) -> i32 {
        10 * i32::from(self.card.attack.0)
            + 5 * self.hp.0
            + 20 * i32::from(self.has(Tags::DIVINE_SHIELD))
            + 16 * i32::from(self.has(Tags::TAUNT))
            + 18 * i32::from(self.has(Tags::POISONOUS))
            + 8 * i32::from(self.card.attack.0) * i32::from(self.has(Tags::WINDFURY))
    }
    pub fn ready(&self) -> bool {
        self.active()
            && !self.frozen
            && !self.has(Tags::CANT_ATTACK)
            && self.card.attack.0 > 0
            && self.swings < 1 + u8::from(self.has(Tags::WINDFURY))
            && (!self.fresh || self.card.tags.intersects(Tags::CHARGE | Tags::RUSH))
    }
    pub fn can_hit_hero(&self) -> bool {
        !self.fresh || self.has(Tags::CHARGE)
    }
    pub fn buff(&mut self, a: i16, h: i32) {
        self.card.buff(a, h);
        self.hp.0 += h;
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Weapon {
    pub def: CardId,
    pub attack: Attack,
    pub durability: u16,
    pub tags: Tags,
}

#[derive(Clone, Debug)]
pub struct Public {
    pub class: Class,
    pub board: Vec<Unit>,
    pub weapon: Option<Weapon>,
    pub hp: Health,
    pub maximum: Health,
    pub armor: Armor,
    pub bonus: i32,
    pub swung: bool,
    pub frozen: bool,
    pub powered: bool,
    pub turn: u16,
    pub mana: Mana,
    pub crystals: Mana,
    pub locked: u8,
    pub fatigue: u16,
    pub corpses: Corpses,
    pub husk: bool,
    pub blood: u16,
    pub chef: bool,
    pub storm: Option<u8>,
    pub kindred: bool,
    pub beast: bool,
    pub minions_only: bool,
    pub healed: bool,
    pub minions: u16,
    pub played_minion: bool,
    pub zee: bool,
    pub mug: bool,
    pub aura: u8,
    pub tax: u8,
}

impl Public {
    pub fn new(class: Class) -> Self {
        Self {
            class,
            board: Vec::with_capacity(BOARD),
            weapon: None,
            hp: Health(30),
            maximum: Health(30),
            armor: Armor(0),
            bonus: 0,
            swung: false,
            frozen: false,
            powered: false,
            turn: 0,
            mana: Mana(0),
            crystals: Mana(0),
            locked: 0,
            fatigue: 0,
            corpses: Corpses(0),
            husk: false,
            blood: 0,
            chef: false,
            storm: None,
            kindred: false,
            beast: false,
            minions_only: false,
            healed: false,
            minions: 0,
            played_minion: false,
            zee: false,
            mug: false,
            aura: 0,
            tax: 0,
        }
    }

    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.board.iter().find(|u| u.id == id)
    }
    pub fn unit_mut(&mut self, id: UnitId) -> Option<&mut Unit> {
        self.board.iter_mut().find(|u| u.id == id)
    }
    pub fn effective(&self) -> i32 {
        self.hp.0 + i32::from(self.armor.0)
    }
    pub fn guards(&self) -> impl Iterator<Item = &Unit> {
        self.board
            .iter()
            .filter(|u| u.visible() && u.has(Tags::TAUNT))
    }
    pub fn aura_count(&self, cat: &Definitions, key: &str) -> usize {
        self.board
            .iter()
            .filter(|u| u.active() && !u.silent && cat[u.card.def].key == key)
            .count()
    }
    pub fn attack(&self, cat: &Definitions) -> Attack {
        if self.frozen || self.swung {
            return Attack(0);
        }
        let weapon = self.weapon.map_or(0, |w| i32::from(w.attack.0));
        Attack(
            (self.bonus + weapon + self.aura_count(cat, "JAIL_202") as i32)
                .clamp(0, u16::MAX as i32) as u16,
        )
    }
    pub fn heal(&mut self, amount: u16) {
        let was = self.hp.0;
        self.hp.0 = (was + i32::from(amount)).min(self.maximum.0);
        self.healed |= self.hp.0 > was;
    }
    pub fn gain_armor(&mut self, amount: u16) {
        self.armor.0 = self.armor.0.saturating_add(amount);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Win,
    Loss,
    Draw,
    Open,
}

impl Outcome {
    pub fn signed(self) -> i8 {
        match self {
            Self::Win => 1,
            Self::Loss => -1,
            Self::Draw | Self::Open => 0,
        }
    }
}
