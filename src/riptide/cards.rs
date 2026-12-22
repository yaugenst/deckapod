//! The card language. A card is data: a cost, a body, keywords and lists of
//! effects. The rules, the printed text and the computer all read this one
//! definition.
use super::brain::{FEATURES, WEIGHTS};
use crate::flags::flags;
use anyhow::{Context, Result, ensure};
use bitflags::bitflags;
use serde::{Deserialize, Deserializer, Serialize, de};
use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct CardId(pub u16);

pub const COLORS: usize = 5;
/// The letter of each color in a cost.
pub const LETTERS: [char; COLORS] = ['L', 'D', 'W', 'E', 'K'];
/// How many different lands a library may have.
pub const LANDS: usize = 10;
pub const DECK: usize = 40;

bitflags! {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Keys: u16 {
        const FLYING       = 1 << 0;
        const REACH        = 1 << 1;
        const FIRST_STRIKE = 1 << 2;
        const TRAMPLE      = 1 << 3;
        const LIFELINK     = 1 << 4;
        const DEATHTOUCH   = 1 << 5;
        const VIGILANCE    = 1 << 6;
        const HASTE        = 1 << 7;
        const FLASH        = 1 << 8;
        const HEXPROOF     = 1 << 9;
        const MENACE       = 1 << 10;
        const DEFENDER     = 1 << 11;
        const UNBLOCKABLE  = 1 << 12;
    }
}
impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        flags(d)
    }
}

/// Mana of any color, and mana of particular ones. Written as in "2DD".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cost {
    pub any: u8,
    pub pips: [u8; COLORS],
}
impl Cost {
    pub fn total(&self) -> u8 {
        self.any + self.pips.iter().sum::<u8>()
    }
    pub fn colors(&self) -> impl Iterator<Item = usize> + '_ {
        (0..COLORS).filter(|&c| self.pips[c] > 0)
    }
}
impl<'de> Deserialize<'de> for Cost {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let any = if digits == 0 {
            Ok(0)
        } else {
            text[..digits].parse()
        };
        let mut cost = Self {
            any: any.map_err(de::Error::custom)?,
            ..Self::default()
        };
        for c in text[digits..].chars() {
            let at = LETTERS.iter().position(|&l| l == c);
            cost.pips[at.ok_or_else(|| de::Error::custom(format!("unknown cost {text}")))?] += 1;
        }
        Ok(cost)
    }
}
impl std::fmt::Display for Cost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.any > 0 || self.total() == 0 {
            write!(f, "{}", self.any)?;
        }
        for (letter, &n) in LETTERS.iter().zip(&self.pips) {
            for _ in 0..n {
                write!(f, "{letter}")?;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Creature,
    Instant,
    Sorcery,
    Enchantment,
    Land,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    #[default]
    Creature,
    Enchantment,
    /// A creature or a player.
    Any,
    Player,
    /// Something on the stack that was cast.
    Spell,
    /// A creature card in your graveyard.
    Buried,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Yours,
    Theirs,
}

/// What an effect may aim at or counts. Everything unset means any.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Filter {
    pub what: What,
    pub side: Option<Side>,
    pub with: Keys,
    pub without: Keys,
    /// Attacking or blocking.
    pub fighting: bool,
    /// Not the permanent that owns the effect.
    pub other: bool,
    pub max_power: Option<i16>,
    pub min_power: Option<i16>,
    /// Which spells.
    pub kind: Option<Kind>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum To {
    /// The first thing it aims at.
    #[default]
    Aim,
    /// The second one.
    Second,
    /// The permanent that owns the effect.
    This,
    You,
    Opponent,
    All(Filter),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Amount {
    Fixed(i16),
    Each { each: Filter },
}
impl Default for Amount {
    fn default() -> Self {
        Self::Fixed(1)
    }
}

/// A card named by another card, linked when the library loads. The library
/// lives as long as the program, and so do these few names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named {
    key: &'static str,
    pub id: CardId,
}
impl<'de> Deserialize<'de> for Named {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Self {
            key: String::deserialize(d)?.leak(),
            id: CardId::default(),
        })
    }
}

fn one() -> u8 {
    1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Act {
    Damage {
        n: Amount,
    },
    Destroy,
    Exile,
    /// Back to its owner's hand.
    Bounce,
    /// A spell that is countered never happens. Its owner may be able to pay.
    Counter {
        #[serde(default)]
        unless: u8,
    },
    Draw {
        #[serde(default = "one")]
        n: u8,
    },
    /// That player chooses.
    Discard {
        #[serde(default = "one")]
        n: u8,
    },
    Gain {
        n: Amount,
    },
    Lose {
        n: Amount,
    },
    /// Until the end of the turn.
    Pump {
        #[serde(default)]
        power: i16,
        #[serde(default)]
        toughness: i16,
        #[serde(default)]
        keys: Keys,
    },
    /// Counters that stay.
    Grow {
        #[serde(default = "one")]
        n: u8,
    },
    Token {
        card: Named,
        #[serde(default = "one")]
        n: u8,
    },
    Tap,
    /// Tap it, and it stays tapped through its next untap step.
    Freeze,
    /// Look at the top cards of your deck. Each stays or goes to the bottom.
    Scry {
        #[serde(default = "one")]
        n: u8,
    },
    /// Put a basic land from your deck onto the table, tapped.
    Settle,
    /// The creature card goes back to your hand.
    Salvage,
    /// The first and the second deal damage to each other.
    Fight,
    /// No combat damage this turn.
    Fog,
    /// That player gives up a creature of their choice.
    Sacrifice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Effect {
    #[serde(flatten)]
    pub act: Act,
    #[serde(default)]
    pub to: To,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    /// It enters the table.
    Enters,
    Dies,
    Attacks,
    /// It deals combat damage to a player.
    Hits,
    /// You cast an instant or a sorcery.
    Cast,
    /// Another creature of yours enters.
    Joins,
    /// Another creature of yours dies.
    Falls,
    /// Your turn begins.
    Dawn,
    /// You pay for it, whenever you could cast an instant.
    Use,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ability {
    pub when: When,
    #[serde(default)]
    pub cost: Cost,
    /// Also turn it sideways, or give it up.
    #[serde(default)]
    pub tap: bool,
    #[serde(default)]
    pub sacrifice: bool,
    #[serde(default)]
    pub aims: Vec<Filter>,
    pub effects: Vec<Effect>,
}

/// What a permanent does for others while it is on the table. An enchantment
/// with a host lends to that creature only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Lend {
    pub power: i16,
    pub toughness: i16,
    pub keys: Keys,
    /// Can't attack or block.
    pub held: bool,
    pub other: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Def {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    #[serde(default)]
    pub cost: Cost,
    /// Power and toughness.
    #[serde(default)]
    pub body: [i16; 2],
    #[serde(default)]
    pub keys: Keys,
    #[serde(default)]
    pub aims: Vec<Filter>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub abilities: Vec<Ability>,
    pub lend: Option<Lend>,
    /// The colors a land gives.
    #[serde(default)]
    pub gives: String,
    /// A land that enters tapped.
    #[serde(default)]
    pub slow: bool,
    /// Never in a deck.
    #[serde(default)]
    pub token: bool,
    /// Which drawing the page uses.
    #[serde(default)]
    pub art: String,
    #[serde(skip)]
    pub land: u8,
}
impl Def {
    /// Castable whenever you may answer.
    pub fn quick(&self) -> bool {
        self.kind == Kind::Instant || self.keys.contains(Keys::FLASH)
    }
    pub fn is_spell(&self) -> bool {
        matches!(self.kind, Kind::Instant | Kind::Sorcery)
    }
    /// An enchantment that sits on a creature.
    pub fn is_aura(&self) -> bool {
        self.kind == Kind::Enchantment && !self.aims.is_empty()
    }
    pub fn color_mask(&self) -> u8 {
        let mut mask = 0;
        for (c, letter) in LETTERS.iter().enumerate() {
            if self.cost.pips[c] > 0 || self.gives.contains(*letter) {
                mask |= 1 << c;
            }
        }
        mask
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeckForm {
    id: String,
    name: String,
    blurb: String,
    cards: Vec<(u8, String)>,
}
#[derive(Clone, Debug)]
pub struct Deck {
    pub id: String,
    pub name: String,
    pub blurb: String,
    pub cards: Vec<CardId>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Form {
    cards: Vec<Def>,
    decks: Vec<DeckForm>,
}

#[derive(Clone, Debug)]
pub struct Library {
    pub cards: Vec<Def>,
    pub decks: Vec<Deck>,
    /// Which colors each kind of land gives, and the card it is.
    pub gives: [u8; LANDS],
    pub lands: Vec<CardId>,
    /// A basic land gives one color and never enters tapped.
    pub basic: [bool; LANDS],
    /// How the computer judges a position.
    pub(super) weights: [f32; FEATURES],
}

impl Library {
    pub fn parse(text: &'static str) -> Result<Self> {
        let mut form: Form = serde_json::from_str(text)?;
        let index: HashMap<String, CardId> = (form.cards.iter().enumerate())
            .map(|(i, c)| (c.id.clone(), CardId(i as u16)))
            .collect();
        ensure!(index.len() == form.cards.len(), "A card id is used twice");
        let find = |id: &str| {
            let found = index.get(id).copied();
            found.with_context(|| format!("Unknown card {id}"))
        };
        let (mut gives, mut basic, mut lands) = ([0; LANDS], [false; LANDS], vec![]);
        for (i, card) in form.cards.iter_mut().enumerate() {
            let lists = std::iter::once(&mut card.effects)
                .chain(card.abilities.iter_mut().map(|a| &mut a.effects));
            for effect in lists.flatten() {
                if let Act::Token { card, .. } = &mut effect.act {
                    card.id = find(card.key)?;
                }
            }
            card.check().with_context(|| card.id.clone())?;
            if card.kind == Kind::Land {
                ensure!(lands.len() < LANDS, "Too many lands");
                card.land = lands.len() as u8;
                gives[lands.len()] = card.color_mask();
                basic[lands.len()] = card.gives.len() == 1 && !card.slow;
                lands.push(CardId(i as u16));
            }
        }
        let mut decks = vec![];
        for deck in form.decks {
            let mut cards = vec![];
            for (n, id) in &deck.cards {
                let id = find(id)?;
                ensure!(!form.cards[usize::from(id.0)].token, "A token in a deck");
                cards.extend(std::iter::repeat_n(id, (*n).into()));
            }
            ensure!(
                cards.len() == DECK,
                "{} has {} cards",
                deck.name,
                cards.len()
            );
            // Paying with lands is only worked out for this many.
            let colors =
                (cards.iter()).fold(0, |m, &c| m | form.cards[usize::from(c.0)].color_mask());
            ensure!(
                colors.count_ones() <= 2,
                "{} has too many colors",
                deck.name
            );
            decks.push(Deck {
                id: deck.id,
                name: deck.name,
                blurb: deck.blurb,
                cards,
            });
        }
        Ok(Self {
            cards: form.cards,
            decks,
            gives,
            lands,
            basic,
            weights: WEIGHTS,
        })
    }
    pub fn standard() -> &'static Self {
        static SET: OnceLock<Library> = OnceLock::new();
        SET.get_or_init(|| {
            Self::parse(include_str!("../../cards/riptide.json")).expect("the card set is valid")
        })
    }
    pub fn card(&self, id: CardId) -> &Def {
        &self.cards[usize::from(id.0)]
    }
    pub fn find(&self, id: &str) -> Option<CardId> {
        let at = self.cards.iter().position(|c| c.id == id)?;
        Some(CardId(at as u16))
    }
}

impl Def {
    /// Refuse a card that could not do what it says.
    fn check(&self) -> Result<()> {
        let creature = self.kind == Kind::Creature;
        ensure!(
            creature == (self.body != [0; 2]),
            "Only creatures have a body"
        );
        ensure!(
            self.is_spell() == !self.effects.is_empty(),
            "Only instants and sorceries have effects of their own"
        );
        ensure!(
            (self.kind == Kind::Land) == !self.gives.is_empty(),
            "Only lands give mana"
        );
        ensure!(
            self.kind == Kind::Land || self.token || self.cost.total() > 0,
            "It costs nothing"
        );
        aimed(&self.aims, &self.effects)?;
        for ability in &self.abilities {
            aimed(&ability.aims, &ability.effects)?;
            let paid = ability.cost.total() > 0 || ability.tap || ability.sacrifice;
            ensure!(
                paid == (ability.when == When::Use),
                "Only an ability you use has a cost"
            );
            ensure!(
                ability.when == When::Use || ability.aims.len() < 2,
                "What goes off by itself aims at one thing at most"
            );
        }
        Ok(())
    }
}
fn aimed(aims: &[Filter], effects: &[Effect]) -> Result<()> {
    ensure!(aims.len() <= 2, "It aims at too much");
    for effect in effects {
        let needs = match (effect.act, effect.to) {
            (Act::Fight, _) | (_, To::Second) => 2,
            (Act::Fog | Act::Token { .. } | Act::Scry { .. } | Act::Settle, _) => 0,
            (_, To::Aim) => 1,
            _ => 0,
        };
        ensure!(aims.len() >= needs, "It needs something to aim at");
    }
    Ok(())
}
