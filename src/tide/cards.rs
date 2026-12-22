//! The language of shells, bottles and guests. Like the duel's cards they are
//! data: the scorer, the printed text and the AI read one definition, so a new
//! shell means editing JSON and nothing else.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Deserializer, Serialize, de};
use std::{collections::HashSet, sync::OnceLock};

pub const KINDS: usize = 10;

/// Poker hands from the weakest to the strongest.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    High,
    Pair,
    TwoPair,
    Three,
    Straight,
    Flush,
    FullHouse,
    Four,
    StraightFlush,
    Five,
}
pub const ALL: [Kind; KINDS] = [
    Kind::High,
    Kind::Pair,
    Kind::TwoPair,
    Kind::Three,
    Kind::Straight,
    Kind::Flush,
    Kind::FullHouse,
    Kind::Four,
    Kind::StraightFlush,
    Kind::Five,
];

/// Clubs and spades are black, diamonds and hearts are red. The two halves of
/// the order matter to shells that blend suits of one color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Suit {
    #[default]
    Clubs,
    Spades,
    Diamonds,
    Hearts,
}
pub const SUITS: [Suit; 4] = [Suit::Clubs, Suit::Spades, Suit::Diamonds, Suit::Hearts];

/// What a bottle can do to a playing card. A card wears one coat at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Coat {
    #[default]
    None,
    /// More points when it scores.
    Sandy,
    /// More mult when it scores.
    Coral,
    /// Multiplies when it scores, then may shatter.
    Glass,
    /// Multiplies while it stays in hand.
    Anchor,
    /// Pays while it is still in hand when the tide is beaten.
    Gilded,
    /// Counts as every suit.
    Foamy,
    /// Scores twice.
    Echo,
}

pub const SANDY: f64 = 40.;
pub const CORAL: f64 = 5.;
pub const GLASS: f64 = 2.;
/// One in this many glass cards shatters after scoring.
pub const BRITTLE: u32 = 4;
pub const ANCHOR: f64 = 1.5;
pub const GILDED: i16 = 3;

/// Which ranks a shell cares about, as a bit for each rank from 2 to 14.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ranks(pub u16);
impl Ranks {
    pub const COURT: Self = Self(1 << 11 | 1 << 12 | 1 << 13);
    pub const EVEN: Self = Self(1 << 2 | 1 << 4 | 1 << 6 | 1 << 8 | 1 << 10);
    pub const ODD: Self = Self(1 << 3 | 1 << 5 | 1 << 7 | 1 << 9 | 1 << 14);
    pub fn has(self, rank: u8) -> bool {
        self.0 & 1 << rank != 0
    }
}
impl<'de> Deserialize<'de> for Ranks {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Form {
            Group(String),
            One(u8),
        }
        Ok(match Form::deserialize(d)? {
            Form::Group(name) => match name.as_str() {
                "court" => Self::COURT,
                "even" => Self::EVEN,
                "odd" => Self::ODD,
                _ => return Err(de::Error::custom(format!("unknown ranks {name}"))),
            },
            Form::One(rank @ 2..=14) => Self(1 << rank),
            Form::One(rank) => return Err(de::Error::custom(format!("unknown rank {rank}"))),
        })
    }
}

/// The moment an effect fires. The first six belong to a hand being scored, in
/// this order for each card and then for the hand as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    /// A hand is played, before anything scores.
    Hand,
    /// A card scores.
    Card,
    /// For each card that stays in hand.
    Held,
    /// After the cards, from the left end of the shelf to the right.
    Total,
    /// Another shell adds mult. A reaction never sets off a reaction.
    Mult,
    /// For each card you discard.
    Discard,
    /// A tide comes in.
    Start,
    /// A tide is beaten.
    End,
    /// You buy a star.
    Star,
}

/// All conditions must hold. Those about a card mean the one that set it off.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Test {
    pub suit: Option<Suit>,
    pub ranks: Option<Ranks>,
    pub coated: bool,
    /// The first card to score.
    pub first: bool,
    /// The hand contains this, as a full house contains a pair.
    pub contains: Option<Kind>,
    pub max_cards: Option<u8>,
    pub min_cards: Option<u8>,
    /// The last hand of a tide.
    pub last_hand: bool,
    pub no_discards: bool,
    /// No hand of this kind has been played during this tide.
    pub fresh: bool,
}

/// Multiplies the amount of an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Count {
    /// Shells on the shelf, this one included.
    Shells,
    /// Free places on the shelf, this shell's own included.
    Gaps,
    /// Every fifth pearl you own.
    FivePearls,
    Discards,
    /// Cards left to draw.
    Deck,
    /// Cards in the whole deck that wear a coat.
    Coated,
    /// The star level of the played hand.
    Level,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Amount {
    Fixed(f64),
    Word(Word),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    /// What the shell has grown to.
    Grown,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    Points(Amount),
    Mult(Amount),
    /// Multiply the mult.
    Times(Amount),
    Pearls(i16),
    /// The card scores this many more times.
    Again(u8),
    Grow(f64),
    /// The shell itself is gone.
    Break,
    /// Destroy the shell to the right and grow by this much.
    Eat(f64),
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    pub when: When,
    #[serde(default, rename = "if")]
    pub test: Test,
    #[serde(default)]
    pub per: Option<Count>,
    /// Happens one time in this many.
    #[serde(default)]
    pub odds: Option<u32>,
    #[serde(rename = "do")]
    pub act: Act,
}

/// How a shell changes the ones around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Link {
    /// The shell to the right does everything twice.
    Double,
    /// Acts as the shell to its right.
    Right,
    /// Acts as the leftmost shell.
    First,
}

/// Rules a shell changes while you own it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Rules {
    pub hand: i8,
    pub hands: i8,
    pub discards: i8,
    /// Straights and flushes need only four cards.
    pub short: bool,
    /// Straights may skip one rank between two cards.
    pub skips: bool,
    /// Suits of one color count as one suit.
    pub blend: bool,
    /// Every played card scores.
    pub every: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
}

/// A silhouette and its colors, for the page to draw.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Look(pub String, pub String, pub String);

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shell {
    pub id: String,
    pub name: String,
    pub rarity: Rarity,
    pub cost: i16,
    pub look: Look,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub link: Option<Link>,
    #[serde(default)]
    pub rules: Rules,
    /// What it has grown to when you buy it.
    #[serde(default)]
    pub grown: f64,
}
impl Shell {
    /// Multiplying works best after everything that adds.
    pub fn multiplies(&self) -> bool {
        let times = |e: &Effect| matches!(e.act, Act::Times(_)) && e.when == When::Total;
        self.effects.iter().any(times)
    }
}

/// What a bottle does. The first group needs cards from your hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pour {
    Coat(Coat),
    Dye(Suit),
    /// One rank up. A king becomes an ace.
    Raise,
    Destroy,
    /// Add a copy of the card to your hand and deck.
    Copy,
    /// Double your pearls, up to this many more.
    Riches(i16),
    /// A random shell, if there is room.
    Shell,
    /// One more level for the kind of hand you have played most.
    Star,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bottle {
    pub id: String,
    pub name: String,
    /// The most cards it takes. None of them come from the hand if it is zero.
    #[serde(default)]
    pub cards: u8,
    pub pour: Pour,
}

/// The third tide of a night brings a guest with a rule of its own.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Guest {
    pub id: String,
    pub name: String,
    /// Comes on the last night only.
    pub last: bool,
    /// One suit scores nothing. Which one is drawn when the guest is announced.
    pub inks: bool,
    pub courts: bool,
    /// The tide is this many times higher.
    pub height: Option<f64>,
    pub hand: i8,
    pub hands: i8,
    pub no_discards: bool,
    /// Takes this many random cards from your hand after each hand you play.
    pub steals: u8,
    /// Each kind of hand scores only once.
    pub once: bool,
    pub min_cards: u8,
    /// Pearls for each card you play.
    pub toll: i16,
    /// Holds one shell shut during each hand.
    pub pinches: bool,
    /// Base points and mult count half.
    pub halves: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Worth {
    pub points: f64,
    pub mult: f64,
    /// What each further star adds to both.
    pub star: (f64, f64),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Library {
    /// The height of the first tide of each night.
    pub nights: Vec<f64>,
    /// How the three tides of a night compare.
    pub rise: [f64; 3],
    /// Pearls for beating each of them.
    pub reward: [i16; 3],
    pub pearls: i16,
    pub hands: u8,
    pub discards: u8,
    pub hand: u8,
    /// What each poker hand is worth, from a high card to five of a kind.
    pub worth: [Worth; KINDS],
    pub shells: Vec<Shell>,
    pub bottles: Vec<Bottle>,
    pub guests: Vec<Guest>,
    #[serde(skip, default = "super::brain::weights")]
    pub weights: [f32; super::brain::FEATURES],
}
impl Library {
    pub fn parse(json: &str) -> Result<Self> {
        let lib: Self = serde_json::from_str(json).context("Reading a High Tide library")?;
        lib.check()?;
        Ok(lib)
    }
    pub fn standard() -> &'static Self {
        static LIBRARY: OnceLock<Library> = OnceLock::new();
        LIBRARY.get_or_init(|| {
            Self::parse(include_str!("../../cards/high-tide.json"))
                .expect("the built-in set is valid")
        })
    }
    pub fn tides(&self) -> u8 {
        3 * self.nights.len() as u8
    }

    fn check(&self) -> Result<()> {
        let mut seen = HashSet::new();
        let ids = (self.shells.iter().map(|s| &s.id))
            .chain(self.bottles.iter().map(|b| &b.id))
            .chain(self.guests.iter().map(|g| &g.id));
        for id in ids {
            ensure!(seen.insert(id), "{id} is defined twice");
        }
        ensure!(
            self.shells.len() < 64 && self.guests.len() < 32,
            "The library is too large"
        );
        ensure!((1..=20).contains(&self.nights.len()), "A run needs nights");
        ensure!((5..=9).contains(&self.hand), "The hand has an odd size");
        let regular = self.guests.iter().filter(|g| !g.last).count();
        ensure!(regular + 1 >= self.nights.len(), "There are too few guests");
        ensure!(
            self.guests.iter().any(|g| g.last),
            "The last night needs a guest"
        );
        for s in &self.shells {
            let card = |w| matches!(w, When::Card | When::Held | When::Discard);
            let scoring = |w| card(w) || matches!(w, When::Hand | When::Total | When::Mult);
            for e in &s.effects {
                let t = &e.test;
                let about_card = t.suit.is_some() || t.ranks.is_some() || t.coated || t.first;
                ensure!(card(e.when) || !about_card, "{}: no card to test", s.id);
                let adds = matches!(e.act, Act::Points(_) | Act::Mult(_) | Act::Times(_));
                ensure!(
                    !adds || scoring(e.when) && e.when != When::Discard,
                    "{}: nothing scores then",
                    s.id
                );
                let again = matches!(e.act, Act::Again(_));
                ensure!(
                    !again || e.when == When::Card,
                    "{}: only a card can repeat",
                    s.id
                );
                let between = matches!(e.when, When::Start | When::End);
                // What a hand is worth must never depend on luck.
                let luck = e.odds.is_some() || matches!(e.act, Act::Break | Act::Eat(_));
                ensure!(!luck || between, "{}: this only works between tides", s.id);
            }
        }
        for b in &self.bottles {
            let picks = matches!(
                b.pour,
                Pour::Coat(_) | Pour::Dye(_) | Pour::Raise | Pour::Destroy | Pour::Copy
            );
            ensure!(picks == (b.cards > 0), "{}: wrong number of cards", b.id);
        }
        Ok(())
    }
}
