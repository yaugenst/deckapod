//! Resolve names once at the input boundary. A compact ID refers to a definition
//! in one catalog. Multiple instances of the same card share that ID.
use std::{collections::HashMap, ops::Index, str::FromStr};
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::Path};

use anyhow::{Context, Result, bail, ensure};
use bitflags::bitflags;
use serde::{Deserialize, Deserializer, Serialize, de};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct CardId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum Class {
    Druid,
    #[serde(rename = "Death Knight")]
    DeathKnight,
    #[serde(rename = "Demon Hunter")]
    DemonHunter,
    Hunter,
    Mage,
    Paladin,
    Priest,
    Rogue,
    Shaman,
    Warlock,
    Warrior,
}

fn normalized(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

impl FromStr for Class {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        Ok(match normalized(s).as_str() {
            "druid" => Self::Druid,
            "deathknight" | "dk" => Self::DeathKnight,
            "demonhunter" | "dh" => Self::DemonHunter,
            "hunter" => Self::Hunter,
            "mage" => Self::Mage,
            "paladin" => Self::Paladin,
            "priest" => Self::Priest,
            "rogue" => Self::Rogue,
            "shaman" => Self::Shaman,
            "warlock" => Self::Warlock,
            "warrior" => Self::Warrior,
            _ => bail!("unknown class {s:?}"),
        })
    }
}

impl<'de> Deserialize<'de> for Class {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?.parse().map_err(de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Kind {
    #[default]
    Minion,
    Spell,
    Weapon,
    Hero,
    Location,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Resource {
    #[default]
    Mana,
    Health,
    Armor,
    Corpses,
}

bitflags! {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Tags: u16 {
        const TAUNT         = 1 << 0;
        const DIVINE_SHIELD = 1 << 1;
        const STEALTH       = 1 << 2;
        const POISONOUS     = 1 << 3;
        const RUSH          = 1 << 4;
        const CHARGE        = 1 << 5;
        const LIFESTEAL     = 1 << 6;
        const ELUSIVE       = 1 << 7;
        const WINDFURY      = 1 << 8;
        const REBORN        = 1 << 9;
        const CANT_ATTACK   = 1 << 10;
    }
}

// An effect can grant only supported keywords. The broader list of mechanics
// in the card pool also contains non-keyword metadata (e.g. battlecries).
impl<'de> Deserialize<'de> for Tags {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut tags = Self::empty();
        for key in Vec::<String>::deserialize(d)? {
            tags |= Self::from_name(&key)
                .ok_or_else(|| de::Error::custom(format!("unknown keyword {key}")))?;
        }
        Ok(tags)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Grade {
    Base,
    Chef,
    Direct,
    Estimate,
    Omitted,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Body {
    pub count: f64,
    pub attack: f64,
    pub health: f64,
    #[serde(default)]
    pub tags: Tags,
}

fn certain() -> f64 {
    1.0
}

fn probability<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    let p = f64::deserialize(d)?;
    if !(0.0..=1.0).contains(&p) {
        return Err(de::Error::custom("chance must be between zero and one"));
    }
    Ok(p)
}

/// Expected magnitudes can be fractional. Rounding belongs to the resolver.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Effect {
    #[serde(default = "certain", deserialize_with = "probability")]
    pub chance: f64,
    pub delay: u8,
    pub dormant: u8,
    pub damage: f64,
    pub hit: f64,
    pub face: f64,
    pub split: f64,
    pub area: f64,
    pub sweep: f64,
    pub kill: f64,
    pub freeze: f64,
    pub silence: f64,
    pub heal: f64,
    pub armor: f64,
    pub hurt: f64,
    pub hero: f64,
    pub draw: f64,
    pub get: f64,
    pub discard: f64,
    pub mana: f64,
    pub ramp: f64,
    pub cheaper: f64,
    pub discount: f64,
    #[serde(rename = "self")]
    pub self_buff: [f64; 2],
    pub buff: [f64; 2],
    pub team: [f64; 2],
    pub hand: [f64; 2],
    pub flags: Tags,
    pub grant: Tags,
    pub body: Option<Body>,
    pub death: Option<Box<Effect>>,
    pub end: Option<Box<Effect>>,
    pub extra: Option<Box<Effect>>,
}

/// Enemy targets a player may pick for the main effect of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Aim {
    Any,
    Minion,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub grade: Grade,
    /// The engine picks a target when none is given, as policies always do.
    #[serde(default)]
    pub aim: Option<Aim>,
    /// Optional generation flags for source builds that omit them.
    #[serde(rename = "poolTags")]
    pool_tags: Option<Metadata>,
    #[serde(default, rename = "note")]
    _note: de::IgnoredAny,
    #[serde(flatten)]
    pub effect: Effect,
}

impl Profile {
    fn empty(grade: Grade) -> Self {
        Self {
            grade,
            aim: None,
            pool_tags: None,
            _note: de::IgnoredAny,
            effect: Effect {
                chance: 1.0,
                ..Effect::default()
            },
        }
    }
}

#[derive(Debug)]
pub struct Def {
    pub key: String,
    pub name: String,
    pub cost: u8,
    pub attack: i16,
    pub health: i16,
    pub armor: u8,
    pub overload: u8,
    pub elite: bool,
    pub kind: Kind,
    pub resource: Resource,
    pub tags: Tags,
    pub blood: u8,
    pub beast: bool,
    pub undead: bool,
    pub dragon: bool,
    pub murloc: bool,
    pub battlecry: bool,
    pub deathrattle: bool,
    pub quest: bool,
    pub old_god: bool,
    pub standard: bool,
    pub available: bool,
    pub profile: Profile,
    classes: u16,
}

impl Def {
    pub fn allowed(&self, class: Class) -> bool {
        self.classes & (1 << class as u8) != 0
    }

    /// Neutral cards are legal for any class, but belong to none.
    pub fn belongs_to(&self, class: Class) -> bool {
        self.classes != u16::MAX && self.allowed(class)
    }

    fn from_pool(record: PoolCard, profile: Profile, standard: bool) -> Result<Self> {
        let card = record.stats;
        let pool_tags = profile.pool_tags.as_ref().unwrap_or(&card.tags);
        let mut classes = if card.classes.is_empty() { u16::MAX } else { 0 };
        for class in card.classes {
            classes |= if class == "NEUTRAL" {
                u16::MAX
            } else {
                1 << class.parse::<Class>()? as u8
            };
        }
        let race = |name| card.races.iter().any(|r| r == "ALL" || r == name);
        let has = |name| card.mechanics.iter().any(|s| s == name);
        let resource = match card.id.as_str() {
            "BE_042" => Resource::Armor,
            "TIME_612" => Resource::Health,
            "TLC_436" => Resource::Corpses,
            _ => card.cost_resource,
        };
        Ok(Self {
            name: record.name.unwrap_or_else(|| card.id.clone()),
            key: card.id,
            cost: card.cost,
            attack: card.attack.unwrap_or_default(),
            health: card
                .durability
                .filter(|&n| n > 0)
                .or(card.health)
                .unwrap_or_default(),
            armor: card.armor.unwrap_or_default(),
            overload: card.overload,
            elite: card.elite,
            kind: card.kind,
            resource,
            tags: card
                .mechanics
                .iter()
                .filter_map(|s| Tags::from_name(s))
                .collect(),
            blood: card.rune_cost.blood,
            beast: race("BEAST"),
            undead: race("UNDEAD"),
            dragon: race("DRAGON"),
            murloc: race("MURLOC"),
            battlecry: has("BATTLECRY"),
            deathrattle: has("DEATHRATTLE"),
            quest: has("QUEST"),
            old_god: pool_tags.old_god != 0,
            standard,
            available: standard && pool_tags.dont_pick_from_subsets == 0,
            profile,
            classes,
        })
    }
}

/// Import schema for numerical records. Only `id` and `type` are mandatory.
/// Absent classes are neutral. Names default to IDs for data-free exports.
#[derive(Deserialize)]
pub struct PoolCard {
    name: Option<String>,
    #[serde(flatten)]
    stats: Stats,
}

impl From<Stats> for PoolCard {
    fn from(stats: Stats) -> Self {
        Self { name: None, stats }
    }
}
impl PoolCard {
    pub fn id(&self) -> &str {
        &self.stats.id
    }
}

/// The serialized archive contains only these typed, non-display fields.
#[derive(Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Stats {
    pub id: String,
    #[serde(default)]
    cost: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    attack: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    health: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    durability: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    armor: Option<u8>,
    #[serde(default)]
    overload: u8,
    #[serde(default)]
    elite: bool,
    #[serde(rename = "type")]
    kind: Kind,
    #[serde(default)]
    cost_resource: Resource,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mechanics: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub races: Vec<String>,
    #[serde(default, skip_serializing_if = "is_default")]
    rune_cost: Runes,
    #[serde(default, skip_serializing_if = "is_default")]
    tags: Metadata,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    value == &T::default()
}

#[derive(Deserialize, Serialize, Default, PartialEq)]
#[serde(default)]
struct Runes {
    blood: u8,
    frost: u8,
    unholy: u8,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq)]
#[serde(default, rename_all = "SCREAMING_SNAKE_CASE")]
struct Metadata {
    old_god: u8,
    dont_pick_from_subsets: u8,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Deserialize)]
struct Deck {
    name: String,
    cards: Vec<String>,
}

pub struct Catalog {
    definitions: Definitions,
    pub chef: Vec<CardId>,
}

impl std::ops::Deref for Catalog {
    type Target = Definitions;
    fn deref(&self) -> &Definitions {
        &self.definitions
    }
}

/// The immutable card library available to a policy excludes all deck lists.
pub struct Definitions {
    defs: Vec<Def>,
    keys: HashMap<String, CardId>,
    // None marks an ambiguous normalized name. Exact IDs always take priority.
    lookup: HashMap<String, Option<CardId>>,
    pub token: CardId,
    pub coin: CardId,
}

impl Index<CardId> for Definitions {
    type Output = Def;
    fn index(&self, id: CardId) -> &Def {
        &self.defs[usize::from(id.0)]
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read<T: de::DeserializeOwned>(path: &Path) -> Result<T> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_slice(&bytes).with_context(|| format!("parsing {}", path.display()))
}

impl Catalog {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(root: &Path) -> Result<Self> {
        let standard: Vec<PoolCard> = read(&root.join("pool/standard.json"))?;
        let fabled: Vec<PoolCard> = read(&root.join("pool/fabled.json"))?;
        let mut profiles = HashMap::new();
        for entry in fs::read_dir(root.join("strategy/profiles"))? {
            let path = entry?.path();
            if !path.extension().is_some_and(|s| s == "json") {
                continue;
            }
            for (key, profile) in read::<HashMap<String, Profile>>(&path)? {
                ensure!(
                    profiles.insert(key.clone(), profile).is_none(),
                    "duplicate profile {key}"
                );
            }
        }
        for card in standard.iter().chain(&fabled) {
            ensure!(
                profiles.contains_key(&card.stats.id),
                "missing profile for {}",
                card.stats.id
            );
        }
        let deck = read::<Vec<Deck>>(&root.join("meta/opponents.json"))?
            .into_iter()
            .find(|d| d.name == "Chef Druid")
            .context("missing Chef Druid deck")?;
        ensure!(deck.cards.len() == 30, "expected 30 Chef Druid cards");
        Self::from_records(standard, fabled, profiles, &deck.cards)
    }

    /// An independent local import can supply partial profiles or no deck.
    /// A missing effect is always reported as omitted.
    pub fn from_records(
        standard: Vec<PoolCard>,
        fabled: Vec<PoolCard>,
        mut profiles: HashMap<String, Profile>,
        chef: &[String],
    ) -> Result<Self> {
        let mut defs = Vec::with_capacity(standard.len() + fabled.len() + 2);
        for (cards, standard) in [(standard, true), (fabled, false)] {
            for card in cards {
                let profile = profiles
                    .remove(&card.stats.id)
                    .unwrap_or_else(|| Profile::empty(Grade::Omitted));
                defs.push(Def::from_pool(card, profile, standard)?);
            }
        }
        ensure!(
            profiles.is_empty(),
            "profiles without definitions: {:?}",
            profiles.keys()
        );
        let mut special = |id: &str, name: &str, kind| -> Result<_> {
            let index = CardId(u16::try_from(defs.len())?);
            let card = PoolCard {
                name: Some(name.into()),
                stats: Stats {
                    id: id.into(),
                    kind,
                    ..Stats::default()
                },
            };
            defs.push(Def::from_pool(card, Profile::empty(Grade::Base), false)?);
            Ok(index)
        };
        let token = special("_token", "Token", Kind::Minion)?;
        let coin = special("_coin", "Coin", Kind::Spell)?;
        let mut keys = HashMap::new();
        let mut lookup = HashMap::new();
        for (i, def) in defs.iter().enumerate() {
            let id = CardId(i as u16);
            ensure!(!def.key.trim().is_empty(), "empty card ID");
            ensure!(
                keys.insert(def.key.clone(), id).is_none(),
                "duplicate ID {}",
                def.key
            );
            for key in [&def.key, &def.name] {
                let entry = lookup.entry(normalized(key)).or_insert(Some(id));
                if *entry != Some(id) {
                    *entry = None;
                }
            }
        }
        let chef = chef
            .iter()
            .map(|k| {
                keys.get(k)
                    .copied()
                    .with_context(|| format!("unknown deck card {k}"))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            definitions: Definitions {
                defs,
                keys,
                lookup,
                token,
                coin,
            },
            chef,
        })
    }
}

impl Definitions {
    pub fn exact(&self, key: &str) -> Option<CardId> {
        self.keys.get(key).copied()
    }
    pub fn resolve(&self, value: &str) -> Result<CardId> {
        if let Some(id) = self.keys.get(value) {
            return Ok(*id);
        }
        let key = normalized(value);
        ensure!(!key.is_empty(), "empty card name");
        let ambiguous = || format!("ambiguous card {value:?}");
        if let Some(id) = self.lookup.get(&key) {
            return id.with_context(ambiguous);
        }
        let mut found = self
            .lookup
            .iter()
            .filter(|(s, _)| s.contains(&key))
            .map(|(_, &id)| id);
        let id = found
            .next()
            .with_context(|| format!("unknown card {value:?}"))?
            .with_context(ambiguous)?;
        ensure!(
            found.all(|other| other == Some(id)),
            "ambiguous card {value:?}"
        );
        Ok(id)
    }

    pub fn iter(&self) -> impl Iterator<Item = (CardId, &Def)> {
        self.defs
            .iter()
            .enumerate()
            .map(|(i, def)| (CardId(i as u16), def))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::from_str;

    #[test]
    fn class_aliases() -> Result<()> {
        for value in ["DK", "deathknight", "Death Knight", "DEATHKNIGHT"] {
            assert_eq!(Class::DeathKnight, value.parse()?);
        }
        assert_eq!(Class::DemonHunter, from_str::<Class>(r#""DH""#)?);
        assert_eq!(Class::Druid, from_str::<Class>(r#""DRUID""#)?);
        assert!("other".parse::<Class>().is_err());
        Ok(())
    }

    #[test]
    fn minimal_import_and_unambiguous_names() -> Result<()> {
        let standard = from_str(
            r#"[
            {"id":"A_1","type":"MINION","name":"Oak's Sapling","classes":["SHAMAN","DRUID"],
             "races":["ALL"],"mechanics":["TAUNT","WINDFURY","BATTLECRY"],"runeCost":{"blood":2}},
            {"id":"A1","type":"SPELL","name":"Oak Leaf","costResource":"CORPSES"},
            {"id":"B","type":"WEAPON","health":5,"durability":0,"tags":{"DONT_PICK_FROM_SUBSETS":1}}
        ]"#,
        )?;
        let extras = from_str(r#"[{"id":"C","type":"WEAPON","health":3,"durability":7}]"#)?;
        let cat = Catalog::from_records(standard, extras, HashMap::new(), &["A_1".into()])?;
        let a = cat.resolve("A_1")?;
        assert_eq!(cat.chef, [a]);
        assert_eq!(cat.resolve("sapling")?, a);
        assert_eq!(cat.resolve("Oak’s sapling")?, a);
        assert!(cat.resolve("oak").is_err());
        assert!(cat.resolve("a1").is_err());
        assert!(cat.resolve("missing").is_err());
        assert!(cat.resolve("").is_err());
        let x = &cat[a];
        assert!(x.allowed(Class::Druid) && x.allowed(Class::Shaman) && !x.allowed(Class::Priest));
        assert!(x.belongs_to(Class::Druid) && !x.belongs_to(Class::Priest));
        assert!(x.beast && x.undead && x.dragon && x.murloc && x.battlecry);
        assert_eq!(x.blood, 2);
        assert_eq!(x.tags, Tags::TAUNT | Tags::WINDFURY);
        assert_eq!(x.profile.grade, Grade::Omitted);
        assert_eq!(cat[cat.resolve("A1")?].resource, Resource::Corpses);
        let b = &cat[cat.resolve("B")?];
        assert_eq!(b.name, "B");
        assert!(b.allowed(Class::Warlock) && b.standard && !b.available);
        assert!(!b.belongs_to(Class::Warlock));
        assert_eq!(b.health, 5);
        let c = &cat[cat.resolve("C")?];
        assert!(!c.available && !c.standard);
        assert_eq!(c.health, 7);
        assert_eq!(cat.resolve("Coin")?, cat.coin);
        assert_eq!(cat.resolve("_token")?, cat.token);
        Ok(())
    }

    #[test]
    fn nested_effects_keep_fractional_magnitudes() -> Result<()> {
        let p: Profile = from_str(
            r#"{
          "grade":"estimate","note":"synthetic","body":[2,1.5,2],"self":[2,0],
          "death":{"chance":0.5,"body":[1,2,2,["RUSH","DIVINE_SHIELD"]]},
          "end":{"extra":{"delay":1,"draw":1.5}}
        }"#,
        )?;
        assert_eq!(p.grade, Grade::Estimate);
        let effect = p.effect;
        assert_eq!(effect.chance, 1.0);
        assert_eq!(effect.self_buff, [2.0, 0.0]);
        assert_eq!(effect.body.unwrap().attack, 1.5);
        assert!(effect.body.unwrap().tags.is_empty());
        let death = effect.death.unwrap();
        assert_eq!(death.chance, 0.5);
        assert_eq!(death.body.unwrap().tags, Tags::RUSH | Tags::DIVINE_SHIELD);
        let extra = effect.end.unwrap().extra.unwrap();
        assert_eq!((extra.chance, extra.delay, extra.draw), (1.0, 1, 1.5));
        assert!(from_str::<Profile>(r#"{"grade":"base","bogus":1}"#).is_err());
        assert!(from_str::<Profile>(r#"{"grade":"direct","grant":["UNKNOWN"]}"#).is_err());
        assert!(from_str::<Profile>(r#"{"grade":"estimate","end":{"chance":2}}"#).is_err());
        Ok(())
    }

    #[test]
    fn invalid_imports_fail_at_the_boundary() -> Result<()> {
        let records = || from_str(r#"[{"id":"XY","type":"SPELL"}]"#);
        assert!(Catalog::from_records(records()?, records()?, HashMap::new(), &[]).is_err());
        assert!(Catalog::from_records(records()?, vec![], HashMap::new(), &["XX".into()]).is_err());
        let orphan = from_str(r#"{"Z":{"grade":"base"}}"#)?;
        assert!(Catalog::from_records(records()?, vec![], orphan, &[]).is_err());
        Ok(())
    }

    #[test]
    #[ignore = "requires local benchmark data"]
    fn local_profiles_and_keys() -> Result<()> {
        let cat = Catalog::load(&crate::data_root())?;
        assert_eq!(cat.iter().count(), 1355 + 2);
        assert_eq!(cat.iter().filter(|(_, d)| d.standard).count(), 1326);
        assert_eq!(cat.iter().filter(|(_, d)| d.available).count(), 1293);
        assert_eq!(cat.iter().filter(|(_, d)| d.old_god).count(), 4);
        assert_eq!(cat.chef.len(), 30);
        assert!(
            cat.chef
                .iter()
                .all(|&id| cat[id].profile.grade == Grade::Chef)
        );
        for (i, d) in cat.iter() {
            assert_eq!(cat.resolve(&d.key)?, i);
            assert_eq!(cat.resolve(&d.name)?, i);
        }
        Ok(())
    }
}
