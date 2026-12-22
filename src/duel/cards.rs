//! The card language. A card is data: stats, keywords and lists of effects.
//! The resolver, the printed text and the AI all read this one definition, so
//! adding a card means editing JSON and nothing else.
use anyhow::{Context, Result, bail, ensure};
use bitflags::bitflags;
use serde::{Deserialize, Deserializer, Serialize, de};
use std::{
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct CardId(pub u16);

bitflags! {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Keys: u16 {
        const GUARD   = 1 << 0;
        const SHELL   = 1 << 1;
        const VENOM   = 1 << 2;
        const DRAIN   = 1 << 3;
        const RUSH    = 1 << 4;
        const CHARGE  = 1 << 5;
        const STEALTH = 1 << 6;
        const FLURRY  = 1 << 7;
        const REGROW  = 1 << 8;
        const ROOTED  = 1 << 9;
    }
}

impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut keys = Self::empty();
        for name in Vec::<String>::deserialize(d)? {
            keys |= Self::from_name(&name.to_ascii_uppercase())
                .ok_or_else(|| de::Error::custom(format!("unknown keyword {name}")))?;
        }
        Ok(keys)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Unit,
    Spell,
    /// A hero's once-per-turn ability.
    Power,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tribe {
    Crab,
    Fish,
    Jelly,
    Bird,
    Ghost,
    Leviathan,
}

/// Everything is relative to the side that owns the effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Characters,
    Units,
    OtherUnits,
    Enemies,
    EnemyUnits,
    Allies,
    AllyUnits,
    OtherAllyUnits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "FilterForm")]
pub struct Filter {
    pub group: Group,
    pub tribe: Option<Tribe>,
    pub min_attack: Option<i16>,
    pub max_attack: Option<i16>,
    pub damaged: bool,
}

// Accept "enemy_units" as shorthand for {"group": "enemy_units"}.
#[derive(Deserialize)]
#[serde(untagged)]
enum FilterForm {
    Plain(Group),
    Full(FilterFields),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FilterFields {
    group: Group,
    tribe: Option<Tribe>,
    min_attack: Option<i16>,
    max_attack: Option<i16>,
    #[serde(default)]
    damaged: bool,
}
impl From<FilterForm> for Filter {
    fn from(form: FilterForm) -> Self {
        let f = match form {
            FilterForm::Full(f) => f,
            FilterForm::Plain(group) => FilterFields {
                group,
                tribe: None,
                min_attack: None,
                max_attack: None,
                damaged: false,
            },
        };
        Self {
            group: f.group,
            tribe: f.tribe,
            min_attack: f.min_attack,
            max_attack: f.max_attack,
            damaged: f.damaged,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// Chosen by the player along with the card.
    Picked,
    /// The unit that owns the effect.
    This,
    /// The unit that set off the trigger.
    It,
    Hero,
    EnemyHero,
    Neighbors,
    All(Filter),
    Random(Filter),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    Hand,
    EnemyHand,
    /// Spells you have cast this turn, including this one.
    Spells,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Amount {
    Fixed(i16),
    Each { each: Filter },
    Of(Measure),
}
impl Default for Amount {
    fn default() -> Self {
        Self::Fixed(0)
    }
}

/// A card named in another card's text, linked when the library loads.
#[derive(Debug, Deserialize)]
#[serde(from = "String")]
pub struct Named {
    key: String,
    pub id: CardId,
}
impl From<String> for Named {
    fn from(key: String) -> Self {
        Self {
            key,
            id: CardId::default(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pool {
    pub kind: Option<Kind>,
    pub tribe: Option<Tribe>,
    pub min_cost: Option<u8>,
    pub max_cost: Option<u8>,
    #[serde(skip)]
    pub index: u8,
}

fn one() -> Amount {
    Amount::Fixed(1)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Damage {
        n: Amount,
        to: Target,
    },
    Heal {
        n: Amount,
        to: Target,
    },
    Armor(Amount),
    Buff {
        #[serde(default)]
        attack: Amount,
        #[serde(default)]
        health: Amount,
        #[serde(default)]
        keys: Keys,
        /// Attack that wears off at the end of the turn.
        #[serde(default)]
        fleeting: bool,
        to: Target,
    },
    Destroy(Target),
    Freeze(Target),
    Silence(Target),
    Return(Target),
    Draw(Amount),
    Summon {
        card: Named,
        #[serde(default = "one")]
        n: Amount,
    },
    /// Put a named card into your hand. Both players see it happen.
    Gain {
        card: Named,
        #[serde(default = "one")]
        n: Amount,
    },
    /// Look at three cards from a pool and keep one.
    Discover(Pool),
    Choose(Vec<Mode>),
    Mana(u8),
    Crystal(u8),
    Repeat {
        times: Amount,
        #[serde(rename = "do")]
        effects: Vec<Effect>,
    },
    If {
        have: Amount,
        at_least: i16,
        then: Vec<Effect>,
        #[serde(default, rename = "else")]
        otherwise: Vec<Effect>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mode {
    pub name: String,
    #[serde(rename = "do")]
    pub effects: Vec<Effect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    TurnStart,
    TurnEnd,
    /// After its owner casts a spell.
    Cast,
    /// After its owner summons another unit.
    Summon,
    /// After another friendly unit dies.
    AllyDeath,
    /// After this survives damage.
    Hurt,
    /// After this attacks and survives.
    Attack,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    pub when: When,
    pub tribe: Option<Tribe>,
    #[serde(rename = "do")]
    pub effects: Vec<Effect>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Aura {
    /// Extra attack for other friendly units, optionally from one tribe.
    Attack {
        n: i16,
        tribe: Option<Tribe>,
        #[serde(default)]
        neighbors: bool,
    },
    /// Your cards of this kind cost less.
    Cheaper { n: u8, kind: Kind },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    id: String,
    name: String,
    #[serde(default)]
    kind: Kind,
    #[serde(default)]
    cost: u8,
    #[serde(default)]
    body: [i16; 2],
    #[serde(default)]
    keys: Keys,
    tribe: Option<Tribe>,
    crew: Option<String>,
    #[serde(default)]
    token: bool,
    aim: Option<Filter>,
    #[serde(default)]
    play: Vec<Effect>,
    #[serde(default)]
    death: Vec<Effect>,
    #[serde(default)]
    on: Vec<Trigger>,
    aura: Option<Aura>,
    /// Costs this much less.
    #[serde(default)]
    cheaper: Amount,
    art: String,
}

#[derive(Debug)]
pub struct Def {
    pub key: String,
    pub name: String,
    pub kind: Kind,
    pub cost: u8,
    pub attack: i16,
    pub health: i16,
    pub keys: Keys,
    pub tribe: Option<Tribe>,
    pub crew: Option<String>,
    pub token: bool,
    pub aim: Option<Filter>,
    pub play: Vec<Effect>,
    pub death: Vec<Effect>,
    pub on: Vec<Trigger>,
    pub aura: Option<Aura>,
    pub cheaper: Amount,
    pub art: String,
    pub text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeckRecord {
    id: String,
    name: String,
    blurb: String,
    power: String,
    cards: BTreeMap<String, u8>,
}

#[derive(Debug)]
pub struct Deck {
    pub key: String,
    pub name: String,
    pub blurb: String,
    pub power: CardId,
    pub cards: Vec<CardId>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Set {
    coin: String,
    cards: Vec<Record>,
    decks: Vec<DeckRecord>,
}

pub const DECK: usize = 40;

#[derive(Debug)]
pub struct Library {
    pub cards: Vec<Def>,
    pub decks: Vec<Deck>,
    pub coin: CardId,
    /// Candidates for each discover effect, computed once.
    pub pools: Vec<Vec<CardId>>,
}

impl std::ops::Index<CardId> for Library {
    type Output = Def;
    fn index(&self, id: CardId) -> &Def {
        &self.cards[usize::from(id.0)]
    }
}

// Visit every effect, including those nested in branches and modes.
fn walk<'a>(
    effects: &'a mut [Effect],
    visit: &mut dyn FnMut(&mut Effect) -> Result<()>,
) -> Result<()> {
    for effect in effects {
        visit(effect)?;
        match effect {
            Effect::Repeat { effects, .. } => walk(effects, visit)?,
            Effect::If {
                then, otherwise, ..
            } => {
                walk(then, visit)?;
                walk(otherwise, visit)?;
            }
            Effect::Choose(modes) => {
                for mode in modes {
                    walk(&mut mode.effects, visit)?;
                }
            }
            _ => (),
        }
    }
    Ok(())
}

fn target(effect: &Effect) -> Option<Target> {
    match effect {
        Effect::Damage { to, .. }
        | Effect::Heal { to, .. }
        | Effect::Buff { to, .. }
        | Effect::Destroy(to)
        | Effect::Freeze(to)
        | Effect::Silence(to)
        | Effect::Return(to) => Some(*to),
        _ => None,
    }
}

impl Library {
    /// The set that ships with Deckapod.
    pub fn standard() -> &'static Self {
        static SET: OnceLock<Library> = OnceLock::new();
        SET.get_or_init(|| {
            Self::parse(include_str!("../../cards/low-tide.json"))
                .unwrap_or_else(|e| panic!("The built-in card set is invalid: {e:#}"))
        })
    }

    pub fn parse(json: &str) -> Result<Self> {
        let set: Set = serde_json::from_str(json)?;
        let mut ids = HashMap::new();
        for (i, card) in set.cards.iter().enumerate() {
            let id = CardId(u16::try_from(i)?);
            ensure!(
                ids.insert(card.id.clone(), id).is_none(),
                "duplicate card {}",
                card.id
            );
        }
        let find = |key: &str| {
            ids.get(key)
                .copied()
                .with_context(|| format!("unknown card {key}"))
        };
        let units: Vec<_> = set.cards.iter().map(|c| c.kind == Kind::Unit).collect();
        let mut specs: Vec<Pool> = vec![];
        let mut cards = vec![];
        for mut card in set.cards {
            Self::link(&mut card, &find, &units, &mut specs)
                .with_context(|| format!("checking {}", card.id))?;
            cards.push(Def {
                key: card.id,
                name: card.name,
                kind: card.kind,
                cost: card.cost,
                attack: card.body[0],
                health: card.body[1],
                keys: card.keys,
                tribe: card.tribe,
                crew: card.crew,
                token: card.token || card.kind == Kind::Power,
                aim: card.aim,
                play: card.play,
                death: card.death,
                on: card.on,
                aura: card.aura,
                cheaper: card.cheaper,
                art: card.art,
                text: String::new(),
            });
        }
        let pools = specs
            .iter()
            .map(|p| {
                let pool: Vec<_> = (0..cards.len() as u16)
                    .map(CardId)
                    .filter(|&id| {
                        let c = &cards[usize::from(id.0)];
                        !c.token
                            && p.kind.is_none_or(|k| k == c.kind)
                            && (p.tribe.is_none() || p.tribe == c.tribe)
                            && p.min_cost.is_none_or(|n| c.cost >= n)
                            && p.max_cost.is_none_or(|n| c.cost <= n)
                    })
                    .collect();
                ensure!(pool.len() >= 3, "a discover pool needs three cards: {p:?}");
                Ok(pool)
            })
            .collect::<Result<_>>()?;
        let mut library = Self {
            coin: find(&set.coin)?,
            cards,
            pools,
            decks: vec![],
        };
        for deck in set.decks {
            let power = find(&deck.power)?;
            ensure!(
                library[power].kind == Kind::Power,
                "{} is not a power",
                deck.power
            );
            let mut list = vec![];
            for (key, n) in &deck.cards {
                let id = find(key)?;
                let card = &library[id];
                ensure!(!card.token, "{key} cannot start in a deck");
                ensure!(
                    card.crew.as_ref().is_none_or(|crew| *crew == deck.id),
                    "{key} belongs to another crew than {}",
                    deck.id
                );
                ensure!((1..=2).contains(n), "{key} needs one or two copies");
                list.extend(std::iter::repeat_n(id, usize::from(*n)));
            }
            ensure!(
                list.len() == 30,
                "{} has {} cards, not 30",
                deck.id,
                list.len()
            );
            library.decks.push(Deck {
                key: deck.id,
                name: deck.name,
                blurb: deck.blurb,
                power,
                cards: list,
            });
        }
        ensure!(library.decks.len() >= 2, "a set needs two decks");
        for i in 0..library.cards.len() {
            library.cards[i].text = super::text::describe(&library, &library.cards[i]);
        }
        Ok(library)
    }

    // Resolve names, and reject combinations the resolver has no meaning for.
    fn link(
        card: &mut Record,
        find: &dyn Fn(&str) -> Result<CardId>,
        units: &[bool],
        pools: &mut Vec<Pool>,
    ) -> Result<()> {
        let unit = card.kind == Kind::Unit;
        ensure!(!unit || card.body[1] > 0, "a unit needs health");
        ensure!(
            unit || (card.keys.is_empty()
                && card.death.is_empty()
                && card.on.is_empty()
                && card.aura.is_none()),
            "only units have keywords, triggers and auras"
        );
        let aimed = card.aim.is_some();
        let mut picks = false;
        let mut check = |effect: &mut Effect, play: bool| -> Result<()> {
            match target(effect) {
                Some(Target::Picked) => {
                    ensure!(play && aimed, "a picked target needs an aim");
                    picks = true;
                }
                Some(Target::This | Target::Neighbors) => ensure!(unit, "a spell has no body"),
                Some(Target::It) => ensure!(!play, "only a trigger has a subject"),
                _ => (),
            }
            match effect {
                Effect::Summon { card, .. } => {
                    card.id = find(&card.key)?;
                    ensure!(units[usize::from(card.id.0)], "{} is not a unit", card.key);
                }
                Effect::Gain { card, .. } => card.id = find(&card.key)?,
                Effect::Discover(pool) => {
                    ensure!(play, "only played cards offer choices");
                    pool.index = u8::try_from(pools.len())?;
                    pools.push(Pool { ..*pool });
                }
                Effect::Choose(modes) => {
                    ensure!(play, "only played cards offer choices");
                    ensure!((2..=3).contains(&modes.len()), "offer two or three modes");
                }
                _ => (),
            }
            Ok(())
        };
        walk(&mut card.play, &mut |e| check(e, true))?;
        walk(&mut card.death, &mut |e| check(e, false))?;
        for trigger in &mut card.on {
            walk(&mut trigger.effects, &mut |e| check(e, false))?;
        }
        if aimed && !picks {
            bail!("an aim needs an effect on the picked target");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_set_loads_and_every_card_has_a_home() {
        let lib = Library::standard();
        assert!(lib.decks.len() >= 4);
        for card in lib.cards.iter().filter(|c| c.kind != Kind::Unit) {
            assert!(!card.text.is_empty(), "{} has no text", card.key);
        }
        for (i, card) in lib.cards.iter().enumerate().filter(|(_, c)| !c.token) {
            let used = lib
                .decks
                .iter()
                .any(|d| d.cards.contains(&CardId(i as u16)));
            assert!(used, "{} is in no deck", card.key);
        }
    }

    #[test]
    fn malformed_cards_are_rejected_at_load() {
        let set = |card: &str| {
            format!(
                r#"{{"coin":"x","decks":[],"cards":[{{"id":"x","name":"X","art":"",{card}}}]}}"#
            )
        };
        for (card, reason) in [
            (
                r#""kind":"spell","play":[{"damage":{"n":1,"to":"picked"}}]"#,
                "needs an aim",
            ),
            (
                r#""kind":"spell","aim":"units","play":[{"draw":1}]"#,
                "needs an effect",
            ),
            (r#""kind":"spell","keys":["guard"]"#, "only units"),
            (r#""body":[1,1],"keys":["sparkle"]"#, "unknown keyword"),
            (
                r#""body":[1,1],"death":[{"summon":{"card":"ghost"}}]"#,
                "unknown card ghost",
            ),
            (
                r#""body":[1,1],"death":[{"discover":{}}]"#,
                "only played cards",
            ),
            (r#""body":[1,0]"#, "needs health"),
        ] {
            let error = format!("{:#}", Library::parse(&set(card)).unwrap_err());
            assert!(error.contains(reason), "{card}: {error}");
        }
    }
}
