//! The language of Deep Dive. Cards, finds, creatures and the crab's deals are
//! data. The rules, the printed text and the AI read one definition, so a new
//! card means editing JSON and nothing else.
use crate::flags::flags;
use anyhow::{Context, Result, ensure};
use bitflags::bitflags;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{collections::HashSet, sync::OnceLock};

pub const STATUSES: usize = 12;

/// What can stick to a fighter, with a number that says how much of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Every hit deals this much more.
    Might,
    /// The same, until the end of the turn.
    Rush,
    /// Guard from cards and moves counts this much more.
    Grip,
    /// Takes half as much damage again from hits. One wears off each turn.
    Exposed,
    /// Hits deal a quarter less. One wears off each turn.
    Weary,
    /// Gains a quarter less guard. One wears off each turn.
    Leaky,
    /// Loses this much health each turn, then one less.
    Venom,
    /// Whoever hits it takes this much.
    Spines,
    /// Gains this much guard at the end of its turn. A hit that hurts takes one.
    Crust,
    /// The next hits do nothing.
    Slips,
    /// Guard stays from turn to turn.
    Anchored,
    /// The next attacks count twice.
    Echo,
}
pub const ALL: [Status; STATUSES] = [
    Status::Might,
    Status::Rush,
    Status::Grip,
    Status::Exposed,
    Status::Weary,
    Status::Leaky,
    Status::Venom,
    Status::Spines,
    Status::Crust,
    Status::Slips,
    Status::Anchored,
    Status::Echo,
];
impl Status {
    /// Bad for whoever has it.
    pub fn harmful(self) -> bool {
        matches!(
            self,
            Self::Exposed | Self::Weary | Self::Leaky | Self::Venom
        )
    }
}

/// Something the rules can count for you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Count {
    /// Your guard.
    Guard,
    /// Other cards in your hand.
    Hand,
    /// Cards that sank in this fight.
    Sunk,
    /// Attacks you played this turn before this one.
    Attacks,
    /// Cards you played this turn before this one.
    Cards,
    /// Your might.
    Might,
    /// Venom on the target.
    Venom,
    /// Enemies still standing.
    Foes,
    /// Junk in your hand.
    Junk,
    /// Air this card used up.
    Air,
    /// How often this card was played in this fight.
    Plays,
}

/// A number, or one that grows with something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "Form")]
pub struct Amount {
    pub base: i16,
    pub by: i16,
    pub per: Option<Count>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Form {
    Fixed(i16),
    Each {
        #[serde(default)]
        base: i16,
        #[serde(default = "one")]
        by: i16,
        per: Count,
    },
}
fn one() -> i16 {
    1
}
impl From<Form> for Amount {
    fn from(form: Form) -> Self {
        match form {
            Form::Fixed(base) => Self {
                base,
                by: 0,
                per: None,
            },
            Form::Each { base, by, per } => Self {
                base,
                by,
                per: Some(per),
            },
        }
    }
}
impl Amount {
    pub const ONE: Self = Self {
        base: 1,
        by: 0,
        per: None,
    };
    fn once() -> Self {
        Self::ONE
    }
}

/// Seen from whoever acts. A creature's `target` is you, its `all` its side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum To {
    #[default]
    Target,
    You,
    All,
    Random,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pile {
    Hand,
    Draw,
    Discard,
}

/// What can happen to cards you pick from your hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pick {
    /// Gone for the rest of the fight.
    Sink,
    Discard,
    /// Back on top of the draw pile.
    Tuck,
    /// The better version, for this fight.
    Sharpen,
    /// Another one like it.
    Copy,
    /// Costs nothing this turn.
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum If {
    /// The hit before this one finished its target.
    Kill,
    /// The target has this status.
    Has(Status),
    /// The target means to attack.
    Threat,
    /// No other cards left in your hand.
    Empty,
    /// At least this many other cards played this turn.
    Played(i16),
    /// At least this many cards sank in this fight.
    Sunk(i16),
    /// You have no guard.
    Bare,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Hit {
        n: Amount,
        #[serde(default = "Amount::once")]
        times: Amount,
        #[serde(default)]
        to: To,
        /// Heal by the damage that got through.
        #[serde(default)]
        sap: bool,
    },
    Guard {
        n: Amount,
    },
    Give {
        status: Status,
        n: Amount,
        #[serde(default)]
        to: To,
    },
    Draw {
        n: Amount,
    },
    Air {
        n: Amount,
    },
    Heal {
        n: i16,
    },
    /// You lose health, whatever your guard.
    Hurt {
        n: i16,
    },
    Add {
        card: String,
        #[serde(default = "one")]
        n: i16,
        to: Pile,
        /// Filled in by the loader.
        #[serde(skip)]
        def: u8,
    },
    Pick {
        what: Pick,
        #[serde(default = "one")]
        n: i16,
    },
    /// Without a choice: every card in your hand, or only the junk.
    Every {
        what: Pick,
        #[serde(default)]
        junk: bool,
    },
    /// Multiply what the target has of a status.
    Double {
        status: Status,
        #[serde(default)]
        to: To,
    },
    /// Everything your guard absorbed so far stays: double it.
    DoubleGuard,
    /// This card hits harder each time it is played.
    Grow {
        n: i16,
    },
    When {
        #[serde(rename = "if")]
        test: If,
        then: Vec<Effect>,
    },
    /// For creatures: another one joins.
    Call {
        foe: String,
        #[serde(skip)]
        def: u8,
    },
    Pearls {
        n: i16,
    },
    /// More health for good.
    Grown {
        n: i16,
    },
}

/// A moment in a fight that a power or a find waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    /// The fight begins.
    Fight,
    /// Your turn begins, after you draw.
    Turn,
    /// Your turn ends.
    End,
    Attack,
    Skill,
    Power,
    /// Any card.
    Card,
    /// A card sinks.
    Sink,
    /// You lose health.
    Hurt,
    /// An enemy falls.
    Kill,
    /// Your discard pile is shuffled back.
    Shuffle,
    /// The fight is won.
    Won,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    pub when: When,
    /// Only every so many times.
    #[serde(default)]
    pub every: u8,
    /// Only the first time each turn.
    #[serde(default)]
    pub first: bool,
    /// Only in this turn of a fight.
    #[serde(default)]
    pub turn: u8,
    #[serde(rename = "do")]
    pub effects: Vec<Effect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Attack,
    Skill,
    Power,
    /// Only in the way.
    Junk,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    /// Never offered.
    Basic,
    Common,
    Uncommon,
    Rare,
}

bitflags! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Marks: u8 {
        /// Playing it sinks it.
        const SINKS = 1;
        /// Sinks if it is still in your hand at the end of your turn.
        const DRIFTS = 1 << 1;
        /// Starts in your hand.
        const READY = 1 << 2;
        /// Stays in your hand at the end of your turn.
        const STAYS = 1 << 3;
        /// Costs all the air you have.
        const DEEP = 1 << 4;
        /// Cannot be played.
        const STUCK = 1 << 5;
    }
}

/// One of the two versions of a card.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Face {
    #[serde(default)]
    pub cost: i8,
    #[serde(default, deserialize_with = "flags")]
    pub marks: Marks,
    #[serde(default, rename = "do")]
    pub effects: Vec<Effect>,
    /// What a power does from then on.
    #[serde(default)]
    pub keeps: Vec<Trigger>,
}
impl Face {
    /// Whether it needs an enemy to point at.
    pub fn aimed(&self) -> bool {
        fn aims(e: &Effect) -> bool {
            match e {
                Effect::Hit { to, .. } | Effect::Give { to, .. } | Effect::Double { to, .. } => {
                    *to == To::Target
                }
                Effect::When { test, then } => {
                    matches!(test, If::Has(_) | If::Threat) || then.iter().any(aims)
                }
                _ => false,
            }
        }
        self.effects.iter().any(aims)
    }
}

#[derive(Debug)]
pub struct Card {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub rarity: Rarity,
    pub art: String,
    /// As found, and sharpened.
    pub faces: [Face; 2],
    /// For the computer: rooms further that a run gets with this card, and with
    /// its sharper version, as `deckapod dive gifts` measured them.
    pub worth: [f32; 2],
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Perks {
    /// More air each turn.
    pub air: i8,
    /// More cards each turn.
    pub draw: i8,
    /// More health at once, for good.
    pub health: i16,
    /// Health back after each fight.
    pub mend: i16,
    /// More of 100 pearls after a fight.
    pub pearls: i16,
    /// The trader takes this much of 100 off.
    pub discount: i16,
    /// More cards to pick from after a fight.
    pub choice: u8,
    /// Resting heals this much more.
    pub rest: i16,
    /// No resting any more.
    pub restless: bool,
    /// Survive a deadly hit once with this much of 100 health.
    pub lifebuoy: i16,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Find {
    pub id: String,
    pub name: String,
    pub rarity: Rarity,
    /// Only from the three guardians of the depths.
    #[serde(default)]
    pub grand: bool,
    pub art: String,
    #[serde(default)]
    pub perks: Perks,
    #[serde(default)]
    pub keeps: Vec<Trigger>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    pub name: String,
    #[serde(rename = "do")]
    pub effects: Vec<Effect>,
    /// Turns to wait before it can be used again.
    #[serde(default)]
    pub rest: u8,
    /// How often a creature left alone would do it.
    #[serde(default = "even")]
    pub weight: u8,
    /// Not in the first turns.
    #[serde(default)]
    pub from: u8,
    /// Only below this much of 100 health.
    #[serde(default)]
    pub below: u8,
    /// Only once in a fight.
    #[serde(default)]
    pub once: bool,
}
fn even() -> u8 {
    10
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Foe {
    pub id: String,
    pub name: String,
    pub art: String,
    pub health: [i16; 2],
    #[serde(default)]
    pub starts: Vec<(Status, i16)>,
    pub moves: Vec<Move>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rank {
    Easy,
    Fight,
    Brute,
    Guardian,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shoal {
    pub depth: u8,
    pub rank: Rank,
    pub foes: Vec<String>,
    #[serde(skip)]
    pub defs: Vec<u8>,
}

/// What a deal with the crab can cost or bring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Term {
    Health(i16),
    /// Health you can have at most.
    Limit(i16),
    Pearls(i16),
    /// A find, at random.
    Find,
    /// A random card of this rarity.
    Card(Rarity),
    /// Pick a card to throw overboard.
    Drop,
    /// Pick a card to sharpen.
    Sharpen,
    /// Pick a card to have twice.
    Twin,
    /// Sharpen this many at random.
    Lucky(u8),
    /// Junk that stays in your deck.
    Ballast(u8),
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    pub say: String,
    pub terms: Vec<Term>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deal {
    pub id: String,
    pub name: String,
    /// What the crab has to say about it.
    pub pitch: String,
    pub offers: Vec<Offer>,
}

#[derive(Debug)]
pub struct Library {
    pub health: i16,
    pub air: i8,
    pub draw: i8,
    pub cards: Vec<Card>,
    pub start: Vec<u8>,
    pub finds: Vec<Find>,
    pub foes: Vec<Foe>,
    pub shoals: Vec<Shoal>,
    pub deals: Vec<Deal>,
    /// The junk that a deal can leave in your deck.
    pub ballast: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    health: i16,
    air: i8,
    draw: i8,
    start: Vec<(String, u8)>,
    ballast: String,
    cards: Vec<Entry>,
    finds: Vec<Find>,
    foes: Vec<Foe>,
    shoals: Vec<Shoal>,
    deals: Vec<Deal>,
}

/// A card as written. The sharpened version only names what is different.
#[derive(Deserialize)]
struct Entry {
    id: String,
    name: String,
    kind: Kind,
    rarity: Rarity,
    art: String,
    #[serde(default)]
    worth: [f32; 2],
    #[serde(default)]
    up: Map<String, Value>,
    #[serde(flatten)]
    face: Map<String, Value>,
}
fn card(e: Entry) -> Result<Card> {
    let mut face = e.face;
    let mut read = |more: Map<String, Value>| {
        face.extend(more);
        serde_json::from_value(face.clone().into()).with_context(|| format!("card {}", e.id))
    };
    let faces = [read(Map::new())?, read(e.up)?];
    Ok(Card {
        id: e.id,
        name: e.name,
        kind: e.kind,
        rarity: e.rarity,
        art: e.art,
        faces,
        worth: e.worth,
    })
}

fn place<T>(all: &[T], id: &str, of: impl Fn(&T) -> &str) -> Result<u8> {
    let at = all.iter().position(|x| of(x) == id);
    let at = at.with_context(|| format!("there is no {id}"))?;
    Ok(u8::try_from(at)?)
}

fn link(effects: &mut [Effect], cards: &[Card], foes: &[String]) -> Result<()> {
    for e in effects {
        match e {
            Effect::Add { card, def, .. } => *def = place(cards, card, |c| &c.id)?,
            Effect::Call { foe, def } => *def = place(foes, foe, |f| f)?,
            Effect::When { then, .. } => link(then, cards, foes)?,
            _ => {}
        }
    }
    Ok(())
}

impl Library {
    pub fn standard() -> &'static Self {
        static LIBRARY: OnceLock<Library> = OnceLock::new();
        LIBRARY.get_or_init(|| {
            Self::parse(include_str!("../../cards/deep-dive.json")).expect("the built-in set loads")
        })
    }

    pub fn parse(json: &str) -> Result<Self> {
        let mut file: File = serde_json::from_str(json)?;
        let mut cards: Vec<_> = file.cards.into_iter().map(card).collect::<Result<_>>()?;
        let foes: Vec<_> = file.foes.iter().map(|f| f.id.clone()).collect();
        // Cards can name each other, so their links come once all are known.
        let mut linked = vec![];
        for c in &cards {
            let mut faces = c.faces.clone();
            for face in &mut faces {
                link(&mut face.effects, &cards, &foes)?;
                for t in &mut face.keeps {
                    link(&mut t.effects, &cards, &foes)?;
                }
            }
            linked.push(faces);
        }
        for (c, faces) in cards.iter_mut().zip(linked) {
            c.faces = faces;
        }
        for find in &mut file.finds {
            for t in &mut find.keeps {
                link(&mut t.effects, &cards, &foes)?;
            }
        }
        for foe in &mut file.foes {
            ensure!(!foe.moves.is_empty(), "{} has no moves", foe.id);
            ensure!(
                foe.moves.len() <= super::MOVES,
                "{} has too many moves",
                foe.id
            );
            ensure!(
                foe.moves
                    .iter()
                    .any(|m| m.rest == 0 && m.from == 0 && m.below == 0 && !m.once),
                "{} can run out of moves",
                foe.id
            );
            for m in &mut foe.moves {
                link(&mut m.effects, &cards, &foes)?;
            }
        }
        for shoal in &mut file.shoals {
            let defs = shoal.foes.iter().map(|f| place(&foes, f, |f| f));
            shoal.defs = defs.collect::<Result<_>>()?;
            ensure!(
                (1..=super::FOES).contains(&shoal.defs.len()),
                "a shoal is too big"
            );
        }
        let mut start = vec![];
        for (id, n) in &file.start {
            let def = place(&cards, id, |c| &c.id)?;
            start.extend(std::iter::repeat_n(def, usize::from(*n)));
        }
        let ids = (cards.iter().map(|c| &c.id))
            .chain(file.finds.iter().map(|f| &f.id))
            .chain(&foes);
        let mut seen = HashSet::new();
        for id in ids {
            ensure!(seen.insert(id), "{id} is there twice");
        }
        for depth in 0..super::DEPTHS {
            for rank in [Rank::Easy, Rank::Fight, Rank::Brute, Rank::Guardian] {
                let any = |s: &Shoal| s.depth == depth && s.rank == rank;
                ensure!(
                    file.shoals.iter().any(any),
                    "depth {depth} lacks a {rank:?}"
                );
            }
        }
        Ok(Self {
            health: file.health,
            air: file.air,
            draw: file.draw,
            ballast: place(&cards, &file.ballast, |c| &c.id)?,
            cards,
            start,
            finds: file.finds,
            foes: file.foes,
            shoals: file.shoals,
            deals: file.deals,
        })
    }

    pub fn card(&self, def: u8) -> &Card {
        &self.cards[usize::from(def)]
    }
    pub fn foe(&self, def: u8) -> &Foe {
        &self.foes[usize::from(def)]
    }
    pub fn find(&self, def: u8) -> &Find {
        &self.finds[usize::from(def)]
    }
}
