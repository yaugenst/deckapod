//! The card language. A card is data: stats, keywords and lists of effects.
//! The resolver, the printed text and the AI all read this one definition, so
//! adding a card means editing JSON and nothing else.
use anyhow::{Context, Result, bail, ensure};
use bitflags::{Flags, bitflags};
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
        /// Spells and hero powers cannot aim at it.
        const ELUSIVE = 1 << 10;
        const IMMUNE  = 1 << 11;
        /// Freezes whatever it damages.
        const CHILL   = 1 << 12;
        /// A weapon that pays with attack, not durability, for hitting units.
        const KEEN    = 1 << 13;
    }
}

bitflags! {
    /// A unit can belong to several. Empty in a filter means any.
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Tribes: u32 {
        const CRAB      = 1 << 0;
        const FISH      = 1 << 1;
        const JELLY     = 1 << 2;
        const BIRD      = 1 << 3;
        const GHOST     = 1 << 4;
        const LEVIATHAN = 1 << 5;
        const BEAST     = 1 << 6;
        const DEMON     = 1 << 7;
        const DRAENEI   = 1 << 8;
        const DRAGON    = 1 << 9;
        const ELEMENTAL = 1 << 10;
        const MECH      = 1 << 11;
        const MURLOC    = 1 << 12;
        const NAGA      = 1 << 13;
        const PIRATE    = 1 << 14;
        const QUILBOAR  = 1 << 15;
        const TOTEM     = 1 << 16;
        const UNDEAD    = 1 << 17;
    }
}

/// One name or a list of names.
#[derive(Deserialize)]
#[serde(untagged)]
enum Names {
    One(String),
    Many(Vec<String>),
}
fn flags<'de, D: Deserializer<'de>, F: Flags>(d: D) -> Result<F, D::Error> {
    let names = match Names::deserialize(d)? {
        Names::One(name) => vec![name],
        Names::Many(names) => names,
    };
    let mut out = F::empty();
    for name in names {
        out.insert(
            F::from_name(&name.to_ascii_uppercase())
                .ok_or_else(|| de::Error::custom(format!("unknown keyword {name}")))?,
        );
    }
    Ok(out)
}
impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        flags(d)
    }
}
impl<'de> Deserialize<'de> for Tribes {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        flags(d)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Unit,
    Spell,
    /// Its body is attack and durability.
    Weapon,
    /// A hero's once-per-turn ability.
    Power,
    /// Extra text for a unit already in play.
    Charm,
}

/// Everything is relative to the side that owns the effect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    #[default]
    Characters,
    /// Every character except the unit that owns the effect.
    Others,
    Units,
    OtherUnits,
    Enemies,
    EnemyUnits,
    Allies,
    AllyUnits,
    OtherAllyUnits,
    /// Only the unit that owns the effect.
    This,
    Heroes,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "FilterForm")]
pub struct Filter {
    pub group: Group,
    pub tribe: Tribes,
    pub keys: Keys,
    pub min_attack: Option<i16>,
    pub max_attack: Option<i16>,
    pub damaged: bool,
    pub undamaged: bool,
    pub frozen: bool,
    /// Not the target the player picked.
    pub rest: bool,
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
    #[serde(default)]
    tribe: Tribes,
    #[serde(default)]
    keys: Keys,
    min_attack: Option<i16>,
    max_attack: Option<i16>,
    #[serde(default)]
    damaged: bool,
    #[serde(default)]
    undamaged: bool,
    #[serde(default)]
    frozen: bool,
    #[serde(default)]
    rest: bool,
}
impl std::convert::From<Group> for Filter {
    fn from(group: Group) -> Self {
        Self {
            group,
            ..Self::default()
        }
    }
}
impl std::convert::From<FilterForm> for Filter {
    fn from(form: FilterForm) -> Self {
        match form {
            FilterForm::Plain(group) => group.into(),
            FilterForm::Full(f) => Self {
                group: f.group,
                tribe: f.tribe,
                keys: f.keys,
                min_attack: f.min_attack,
                max_attack: f.max_attack,
                damaged: f.damaged,
                undamaged: f.undamaged,
                frozen: f.frozen,
                rest: f.rest,
            },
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
    /// The units next to the picked one.
    Beside,
    /// The unit that entered play last.
    Newest,
    All(Filter),
    Random(Filter),
    /// This many different ones at random, or all if there are fewer.
    Few(u8, Filter),
    /// All but one, chosen at random.
    Spare(Filter),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    Hand,
    /// Cards in hand besides the one this is about.
    OtherHand,
    /// How many more cards the enemy holds.
    HandGap,
    EnemyHand,
    /// Spells you have cast this turn, including this one.
    Spells,
    /// Cards you played earlier this turn.
    Played,
    Armor,
    Health,
    /// Damage your hero has taken.
    Missing,
    HeroAttack,
    /// Attack of your weapon. The enemy's durability is for destroying it.
    Weapon,
    Durability,
    EnemyDurability,
    Secrets,
    PickedAttack,
    PickedHealth,
    /// One if the picked unit has died, which only shows after the damage.
    PickedDead,
    /// What the units next to this one add up to.
    NextAttack,
    NextHealth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Amount {
    Fixed(i16),
    Each {
        each: Filter,
        #[serde(default = "unit")]
        n: i16,
    },
    Of(Measure),
    Per {
        per: Measure,
        n: i16,
    },
    /// One if the picked target fits.
    Picked {
        picked: Filter,
    },
    /// Cards of a tribe in your hand.
    Held {
        held: Tribes,
    },
    /// Rolled separately for every target.
    Between {
        low: i16,
        high: i16,
    },
}
fn unit() -> i16 {
    1
}
impl Default for Amount {
    fn default() -> Self {
        Self::Fixed(0)
    }
}
impl std::convert::From<i16> for Amount {
    fn from(n: i16) -> Self {
        Self::Fixed(n)
    }
}

/// A card named in another card's text, linked when the library loads.
#[derive(Clone, Debug, Deserialize)]
#[serde(from = "String")]
pub struct Named {
    key: String,
    pub id: CardId,
}
impl std::convert::From<&str> for Named {
    fn from(key: &str) -> Self {
        key.to_owned().into()
    }
}
impl std::convert::From<String> for Named {
    fn from(key: String) -> Self {
        Self {
            key,
            id: CardId::default(),
        }
    }
}

/// Which cards an effect may find. Everything unset means any.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Pool {
    pub kind: Option<Kind>,
    pub tribe: Tribes,
    pub min_cost: Option<u8>,
    pub max_cost: Option<u8>,
    pub min_attack: Option<i16>,
    pub max_attack: Option<i16>,
    pub trap: bool,
    /// Whose cards: your own class and neutral ones unless stated.
    pub from: From,
    #[serde(skip)]
    pub index: u16,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum From {
    #[default]
    Ours,
    Class,
    Foe,
    Any,
}
impl Pool {
    pub fn admits(&self, c: &Def) -> bool {
        !(c.token || c.rare)
            && self.kind.is_none_or(|k| k == c.kind)
            && (self.tribe.is_empty() || self.tribe.intersects(c.tribe))
            && self.min_cost.is_none_or(|n| c.cost >= n)
            && self.max_cost.is_none_or(|n| c.cost <= n)
            && self.min_attack.is_none_or(|n| c.attack >= n)
            && self.max_attack.is_none_or(|n| c.attack <= n)
            && (!self.trap || c.trap.is_some())
    }
}

fn one() -> Amount {
    Amount::Fixed(1)
}

#[derive(Clone, Debug, Deserialize)]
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
        /// Attack that wears off at the end of the turn. The only kind a hero
        /// can have.
        #[serde(default)]
        fleeting: bool,
        to: Target,
    },
    /// Summon one of these at random that you do not have yet.
    Rally(Vec<Named>),
    /// One of these at random.
    Lottery(Vec<Effect>),
    /// Change printed numbers instead of adding to them.
    Set {
        attack: Option<Amount>,
        health: Option<Amount>,
        to: Target,
    },
    /// Exchange attack and health.
    Swap(Target),
    /// Take keywords away.
    Strip {
        keys: Keys,
        to: Target,
    },
    /// Damage dealt one point at a time to random candidates.
    Split {
        n: Amount,
        among: Filter,
    },
    Destroy(Target),
    Freeze(Target),
    Silence(Target),
    /// To its owner's hand, costing this much less from then on.
    Return {
        to: Target,
        #[serde(default)]
        less: i8,
    },
    /// Change sides, for good or until the end of the turn.
    Steal {
        to: Target,
        #[serde(default)]
        fleeting: bool,
    },
    Transform {
        to: Target,
        card: Named,
    },
    /// Turn this unit into a copy of another.
    Mimic(Target),
    /// Summon the unit whose death this is about.
    Revive {
        health: Option<i16>,
    },
    /// Give a unit the text of a charm.
    Attach {
        to: Target,
        card: Named,
    },
    Draw(Amount),
    /// Draw cards of one sort.
    Fetch {
        what: Pool,
        #[serde(default = "one")]
        n: Amount,
        /// They cost this much less from then on.
        #[serde(default)]
        less: i8,
    },
    /// Look at this many cards from your deck, keep one and lose the others.
    Dig(u8),
    /// Lose random cards from hand.
    Discard(Amount),
    /// Put copies of units into play, or into your hand.
    Copy {
        of: Target,
        #[serde(default)]
        hand: bool,
    },
    /// Random cards from a pool: units enter play, others go to your hand.
    Conjure {
        what: Pool,
        #[serde(default = "one")]
        n: Amount,
        #[serde(default)]
        hand: bool,
    },
    /// Copies of random cards the enemy holds or has yet to draw.
    Spy {
        deck: bool,
        #[serde(default = "one")]
        n: Amount,
    },
    Equip(Named),
    /// Improve your weapon, or wear it down.
    Sharpen {
        #[serde(default)]
        attack: Amount,
        #[serde(default)]
        durability: Amount,
    },
    /// Destroy your weapon.
    Disarm,
    /// Destroy all your secrets.
    Expose,
    /// Your next card of this kind this turn costs less.
    Promise {
        less: u8,
        kind: Kind,
        #[serde(default)]
        trap: bool,
    },
    /// Replace your hero power.
    Inherit(Named),
    /// The enemy does this instead of you.
    Rival(Vec<Effect>),
    /// Send the attack being resolved at someone else.
    Redirect(Target),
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
    /// Permanent mana, gained or lost.
    Crystal(i8),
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
    /// The blows of an attack that has been declared.
    #[serde(skip)]
    Strike,
    /// The enemy's secrets look at what just happened.
    #[serde(skip)]
    Spring(Snag),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mode {
    pub name: String,
    /// Asked for after this mode is chosen.
    pub aim: Option<Filter>,
    #[serde(rename = "do")]
    pub effects: Vec<Effect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    TurnStart,
    TurnEnd,
    /// A spell is about to take effect, or has just done so.
    Casting,
    Cast,
    /// Any card is played.
    Play,
    /// A card with overload is played.
    Overload,
    /// Another unit enters play, before and after its own effects.
    Summoning,
    Summon,
    /// Another unit dies.
    AllyDeath,
    /// This survives damage.
    Hurt,
    /// Any unit takes damage, even if it dies of it.
    Wound,
    /// Anyone is healed.
    Mend,
    /// This attacks and survives.
    Attack,
    /// The hero attacks.
    HeroAttack,
    /// A secret is played, or is revealed.
    Hide,
    Reveal,
}

/// Whose doings set off a trigger, seen from its owner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    #[default]
    Own,
    Foe,
    Any,
}
impl Side {
    pub fn covers(self, own: bool) -> bool {
        match self {
            Self::Own => own,
            Self::Foe => !own,
            Self::Any => true,
        }
    }
}

impl Trigger {
    pub fn new(when: When, side: Side, effects: Vec<Effect>) -> Self {
        Self {
            when,
            side,
            tribe: Tribes::empty(),
            of: None,
            effects,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    pub when: When,
    #[serde(default)]
    pub side: Side,
    #[serde(default)]
    pub tribe: Tribes,
    /// The unit that set it off must fit.
    pub of: Option<Filter>,
    #[serde(rename = "do")]
    pub effects: Vec<Effect>,
}

/// What springs a secret. Always something the enemy does on their own turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Snag {
    /// Anyone attacks the hero.
    HeroAttacked,
    /// A unit attacks the hero.
    HeroCharged,
    /// A unit is attacked.
    UnitAttacked,
    /// A unit attacks anything.
    UnitAttacks,
    /// Anyone attacks anything.
    Attack,
    /// A spell is cast.
    Cast,
    /// A unit is played. It is what the effects call "it".
    Play,
    /// A unit dies.
    Fallen,
    /// The hero would die.
    Fatal,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trap {
    pub when: Snag,
    /// Cancel the spell that sprang it.
    #[serde(default)]
    pub counter: bool,
    #[serde(default, rename = "do")]
    pub effects: Vec<Effect>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Aura {
    /// A bonus that lasts while this is in play and the condition holds.
    Bonus {
        #[serde(default)]
        attack: Amount,
        #[serde(default)]
        health: Amount,
        #[serde(default)]
        keys: Keys,
        to: Target,
        #[serde(rename = "while")]
        have: Option<Amount>,
    },
    /// Cards cost less, or more if negative, but never less than the floor.
    Cheaper {
        n: i8,
        kind: Option<Kind>,
        #[serde(default)]
        side: Side,
        #[serde(default)]
        floor: u8,
    },
    /// Your spells deal more damage.
    Spells(i16),
    /// Your weapon hits harder.
    Weapon { n: i16, have: Option<Amount> },
}

/// A card before its names are linked and its text is written.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: Kind,
    #[serde(default)]
    pub cost: u8,
    #[serde(default)]
    pub body: [i16; 2],
    #[serde(default)]
    pub keys: Keys,
    #[serde(default)]
    pub tribe: Tribes,
    pub crew: Option<String>,
    #[serde(default)]
    pub token: bool,
    pub aim: Option<Filter>,
    /// The aim is only for when another card was played this turn.
    #[serde(default)]
    pub combo: bool,
    #[serde(default)]
    pub play: Vec<Effect>,
    #[serde(default)]
    pub death: Vec<Effect>,
    #[serde(default)]
    pub on: Vec<Trigger>,
    #[serde(default)]
    pub aura: Vec<Aura>,
    pub trap: Option<Trap>,
    /// Mana locked next turn.
    #[serde(default)]
    pub overload: u8,
    /// Costs this much less.
    #[serde(default)]
    pub cheaper: Amount,
    pub art: String,
    #[serde(skip)]
    pub class: u16,
    #[serde(skip)]
    pub era: u64,
    /// Printed text to show instead of describing the effects.
    #[serde(skip)]
    pub text: Option<String>,
    /// Never found by random effects.
    #[serde(skip)]
    pub rare: bool,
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
    pub tribe: Tribes,
    pub crew: Option<String>,
    pub token: bool,
    /// Never found by random effects.
    pub rare: bool,
    pub aim: Option<Filter>,
    pub combo: bool,
    pub play: Vec<Effect>,
    pub death: Vec<Effect>,
    pub on: Vec<Trigger>,
    pub aura: Vec<Aura>,
    pub trap: Option<Trap>,
    pub overload: u8,
    pub cheaper: Amount,
    /// Whether it matters who stands next to it.
    pub nearby: bool,
    /// Classes that may use it, one bit each. Zero is for everyone.
    pub class: u16,
    /// The set it belongs to, one bit each.
    pub era: u64,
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

#[derive(Clone, Debug)]
pub struct Deck {
    pub key: String,
    pub name: String,
    pub blurb: String,
    pub power: CardId,
    pub cards: Vec<CardId>,
    pub class: u16,
    /// Every set its cards come from.
    pub era: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub blurb: String,
    pub hero: String,
    pub cards: BTreeMap<String, u8>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Odd {
    #[serde(default)]
    pub play: Vec<Effect>,
    #[serde(default)]
    pub on: Vec<Trigger>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    coin: String,
    /// Armor for whoever goes second, on top of the coin and an extra card.
    #[serde(default)]
    head_start: i16,
    pub cards: Vec<Record>,
    /// Effects for real cards whose text leaves out what they do.
    #[serde(default)]
    pub odd: HashMap<String, Odd>,
    /// Decks of real cards, offered when a card file has all of them.
    #[serde(default)]
    pub lists: Vec<Recipe>,
    decks: Vec<DeckRecord>,
}

pub const DECK: usize = 40;

#[derive(Debug)]
pub struct Library {
    pub cards: Vec<Def>,
    pub decks: Vec<Deck>,
    pub coin: CardId,
    pub head_start: i16,
    /// Candidates for each effect that finds cards, computed once.
    pub pools: Vec<(Pool, Vec<CardId>)>,
    /// How this set's positions are judged. See `brain`.
    pub weights: [f32; super::brain::FEATURES],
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
            Effect::Repeat { effects, .. } | Effect::Rival(effects) | Effect::Lottery(effects) => {
                walk(effects, visit)?
            }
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
        | Effect::Set { to, .. }
        | Effect::Swap(to)
        | Effect::Strip { to, .. }
        | Effect::Destroy(to)
        | Effect::Freeze(to)
        | Effect::Silence(to)
        | Effect::Return { to, .. }
        | Effect::Steal { to, .. }
        | Effect::Transform { to, .. }
        | Effect::Mimic(to)
        | Effect::Attach { to, .. }
        | Effect::Copy { of: to, .. }
        | Effect::Redirect(to) => Some(*to),
        _ => None,
    }
}

impl Library {
    /// The set that ships with Deckapod.
    pub fn standard() -> &'static Self {
        static SET: OnceLock<Library> = OnceLock::new();
        SET.get_or_init(Self::low_tide)
    }

    pub fn low_tide() -> Self {
        Self::parse(include_str!("../../cards/low-tide.json"))
            .unwrap_or_else(|e| panic!("The built-in card set is invalid: {e:#}"))
    }

    pub fn parse(json: &str) -> Result<Self> {
        let mut set: Set = serde_json::from_str(json)?;
        for card in &mut set.cards {
            card.era = 1;
        }
        let library = Self::build(set, &mut |_, error| Err(error))?;
        ensure!(library.decks.len() >= 2, "a set needs two decks");
        for (pool, cards) in &library.pools {
            ensure!(cards.len() >= 3, "a pool needs three cards: {pool:?}");
        }
        Ok(library)
    }

    /// Link a set together. A card that makes no sense keeps only its body, if
    /// `broken` lets it.
    pub fn build(
        set: Set,
        broken: &mut dyn FnMut(&str, anyhow::Error) -> Result<()>,
    ) -> Result<Self> {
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
        let kinds: Vec<_> = set.cards.iter().map(|c| c.kind).collect();
        let mut specs: Vec<Pool> = vec![];
        let mut cards = vec![];
        for mut card in set.cards {
            if let Err(error) = Self::link(&mut card, &find, &kinds, &mut specs) {
                broken(&card.id, error.context(format!("checking {}", card.id)))?;
                card = Record {
                    id: card.id,
                    name: card.name,
                    kind: card.kind,
                    cost: card.cost,
                    body: card.body,
                    tribe: card.tribe,
                    token: card.token,
                    art: card.art,
                    class: card.class,
                    era: card.era,
                    text: card.text,
                    rare: true,
                    ..Record::default()
                };
            }
            let mut nearby = card.aura.iter().any(|a| {
                matches!(
                    a,
                    Aura::Bonus {
                        to: Target::Neighbors,
                        ..
                    }
                )
            });
            walk(&mut card.play, &mut |e| {
                nearby |= target(e) == Some(Target::Neighbors);
                Ok(())
            })?;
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
                token: card.token || matches!(card.kind, Kind::Power | Kind::Charm),
                rare: card.rare,
                aim: card.aim,
                combo: card.combo,
                play: card.play,
                death: card.death,
                on: card.on,
                aura: card.aura,
                trap: card.trap,
                overload: card.overload,
                cheaper: card.cheaper,
                nearby,
                class: card.class,
                era: card.era,
                art: card.art,
                text: card.text.unwrap_or_default(),
            });
        }
        let pools = specs
            .iter()
            .map(|p| {
                let ids = (0..cards.len() as u16).map(CardId);
                let fits = |id: &CardId| p.admits(&cards[usize::from(id.0)]);
                (p.clone(), ids.filter(fits).collect())
            })
            .collect();
        let mut library = Self {
            coin: find(&set.coin)?,
            head_start: set.head_start,
            cards,
            pools,
            weights: super::brain::WEIGHTS,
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
                class: 1,
                era: 1,
            });
        }
        for i in 0..library.cards.len() {
            if library.cards[i].text.is_empty() {
                library.cards[i].text = super::text::describe(&library, &library.cards[i]);
            }
        }
        Ok(library)
    }

    pub fn find(&self, key: &str) -> Option<CardId> {
        let i = self.cards.iter().position(|c| c.key == key)?;
        Some(CardId(i as u16))
    }

    // Resolve names, and reject combinations the resolver has no meaning for.
    fn link(
        card: &mut Record,
        find: &dyn Fn(&str) -> Result<CardId>,
        kinds: &[Kind],
        pools: &mut Vec<Pool>,
    ) -> Result<()> {
        let unit = matches!(card.kind, Kind::Unit | Kind::Charm);
        let lasting = unit || card.kind == Kind::Weapon;
        ensure!(
            !matches!(card.kind, Kind::Unit | Kind::Weapon) || card.body[1] > 0,
            "a unit needs health"
        );
        ensure!(
            lasting
                || (card.keys.is_empty()
                    && card.death.is_empty()
                    && card.on.is_empty()
                    && card.aura.is_empty()),
            "only units have keywords, triggers and auras"
        );
        ensure!(
            card.trap.is_none() || (card.kind == Kind::Spell && card.play.is_empty()),
            "a secret is a spell that only waits"
        );
        let aimed = card.aim.is_some();
        let mut picks = false;
        let mut modal = false;
        let mut check = |effect: &mut Effect, play: bool| -> Result<()> {
            match target(effect) {
                Some(Target::Picked | Target::Beside) => {
                    ensure!(play && (aimed || modal), "a picked target needs an aim");
                    picks = true;
                }
                Some(Target::This | Target::Neighbors) => ensure!(unit, "a spell has no body"),
                Some(Target::It) => ensure!(!play, "only a trigger has a subject"),
                _ => (),
            }
            let named = |card: &mut Named, kind: Kind| -> Result<()> {
                card.id = find(&card.key)?;
                let found = kinds[usize::from(card.id.0)];
                ensure!(found == kind, "{} is a {found:?}, not a {kind:?}", card.key);
                Ok(())
            };
            match effect {
                Effect::Summon { card, .. } | Effect::Transform { card, .. } => {
                    named(card, Kind::Unit)?
                }
                Effect::Rally(cards) => {
                    for card in cards {
                        named(card, Kind::Unit)?;
                    }
                }
                Effect::Equip(card) => named(card, Kind::Weapon)?,
                Effect::Attach { card, .. } => named(card, Kind::Charm)?,
                Effect::Inherit(card) => named(card, Kind::Power)?,
                Effect::Gain { card, .. } => card.id = find(&card.key)?,
                Effect::Discover(pool) | Effect::Conjure { what: pool, .. } => {
                    pool.index = match pools.iter().position(|p| p == pool) {
                        Some(i) => i as u16,
                        None => {
                            pools.push(pool.clone());
                            u16::try_from(pools.len() - 1)?
                        }
                    };
                }
                Effect::Choose(modes) => {
                    ensure!((2..=3).contains(&modes.len()), "offer two or three modes");
                    modal |= modes.iter().any(|m| m.aim.is_some());
                }
                _ => (),
            }
            if matches!(
                effect,
                Effect::Discover(_) | Effect::Choose(_) | Effect::Dig(_)
            ) {
                ensure!(play, "only played cards offer choices");
            }
            Ok(())
        };
        walk(&mut card.play, &mut |e| check(e, true))?;
        walk(&mut card.death, &mut |e| check(e, false))?;
        if let Some(trap) = &mut card.trap {
            walk(&mut trap.effects, &mut |e| check(e, false))?;
        }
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
