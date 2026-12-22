//! Real cards, from a card file the player supplies. Nothing in it ships with
//! Deckapod. Hero powers and the coin are not in such files, so
//! `cards/classic.json` describes those in its own words.
use super::{
    cards::*,
    reader::{self, read},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// One card as the file prints it. Unknown fields are ignored.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Printed {
    id: String,
    name: String,
    text: String,
    #[serde(rename = "type")]
    kind: String,
    set: String,
    cost: u8,
    attack: i16,
    health: i16,
    durability: i16,
    race: String,
    races: Vec<String>,
    card_class: String,
    classes: Vec<String>,
    dbf_id: u32,
}

/// How much of a card's text the engine plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cover {
    Full,
    /// Something is missing, but what is left can be played.
    Part,
    None,
}

pub struct Report {
    pub id: CardId,
    pub cover: Cover,
    /// The first thing it could not read.
    pub unread: Option<String>,
    /// The number deck codes use.
    pub number: u32,
    pub set: String,
}

pub struct Imported {
    pub library: Library,
    /// One entry for each playable card in the file, by the file's own id.
    pub reports: HashMap<String, Report>,
    /// The number each hero has in deck codes, and its class.
    pub heroes: Vec<(u32, String)>,
}

pub const CLASSES: [&str; 11] = [
    "DEATHKNIGHT",
    "DEMONHUNTER",
    "DRUID",
    "HUNTER",
    "MAGE",
    "PALADIN",
    "PRIEST",
    "ROGUE",
    "SHAMAN",
    "WARLOCK",
    "WARRIOR",
];

fn class(name: &str) -> u16 {
    let found = CLASSES.iter().position(|c| *c == name);
    // The first bit is for sets without classes.
    found.map_or(0, |i| 2 << i)
}

/// The class a deck belongs to, as the card file spells it.
pub fn hero(class: u16) -> Option<&'static str> {
    heroes(class).next()
}

/// Every class that can use a card. None at all means that anyone can.
pub fn heroes(class: u16) -> impl Iterator<Item = &'static str> {
    let named = move |(i, name): (usize, &'static str)| (class & (2 << i) != 0).then_some(name);
    CLASSES.into_iter().enumerate().filter_map(named)
}

fn blank(card: &Printed, kind: Kind, era: u64) -> Record {
    let mut classes: u16 = card.classes.iter().map(|c| class(c)).sum();
    if classes == 0 {
        classes = class(&card.card_class);
    }
    let races = card.races.iter().chain([&card.race]);
    let mut tribe = Tribes::empty();
    for race in races {
        tribe |= if race == "ALL" {
            Tribes::all()
        } else {
            reader::tribe(race).unwrap_or_default()
        };
    }
    let health = if kind == Kind::Weapon && card.durability > 0 {
        card.durability
    } else {
        card.health
    };
    Record {
        id: card.id.clone(),
        name: card.name.clone(),
        kind,
        cost: card.cost,
        body: if kind == Kind::Spell {
            [0, 0]
        } else {
            [card.attack, health]
        },
        tribe,
        class: classes,
        era,
        ..Record::default()
    }
}

pub fn import(json: &str) -> Result<Imported> {
    let file: Vec<Printed> = serde_json::from_str(json).context("This is not a card file")?;
    let mut set: Set = serde_json::from_str(include_str!("../../cards/classic.json"))?;
    let kinds: Vec<_> = file
        .iter()
        .map(|c| match c.kind.as_str() {
            "MINION" if c.health > 0 => Some(Kind::Unit),
            "SPELL" => Some(Kind::Spell),
            "WEAPON" if c.health.max(c.durability) > 0 => Some(Kind::Weapon),
            _ => None,
        })
        .collect();
    let mut eras: Vec<&str> = file.iter().map(|c| c.set.as_str()).collect();
    eras.sort_unstable();
    eras.dedup();
    let playable = || {
        file.iter()
            .zip(&kinds)
            .filter_map(|(c, k)| Some((c, (*k)?)))
    };
    let mut names: HashMap<&str, Vec<&Printed>> = HashMap::new();
    for (card, _) in playable() {
        names.entry(&card.name).or_default().push(card);
    }
    let mut known: HashSet<String> = set.cards.iter().map(|c| c.id.clone()).collect();
    let mut found = vec![];
    for (card, kind) in playable() {
        if !known.insert(card.id.clone()) {
            continue;
        }
        let era = eras.binary_search(&card.set.as_str()).unwrap_or(0);
        // More sets than bits share the last one.
        let blank = blank(card, kind, 1 << era.min(63));
        // A card means the version of another card from its own set.
        let find = |name: &str| {
            let all = names.get(name)?;
            let same = all.iter().find(|c| c.set == card.set);
            Some(same.unwrap_or(&all[0]).id.clone())
        };
        let mut reading = read(blank, &card.text, &find);
        // Reprints share an id apart from a prefix.
        let plain = ["VAN_", "CORE_"]
            .iter()
            .find_map(|p| card.id.strip_prefix(p));
        if reading.unread.is_some()
            && let Some(odd) = set.odd.get(plain.unwrap_or(&card.id))
        {
            reading.card.play.clone_from(&odd.play);
            reading.card.on.clone_from(&odd.on);
            reading.unread = None;
        }
        reading.card.rare = reading.unread.is_some();
        reading.card.text = Some(reader::plain(&card.text));
        for token in reading.tokens {
            if known.insert(token.id.clone()) {
                set.cards.push(token);
            }
        }
        found.push((card, reading.unread));
        set.cards.push(reading.card);
    }
    let lists = std::mem::take(&mut set.lists);
    let mut broken = HashMap::new();
    let mut library = Library::build(set, &mut |id, error| {
        broken.insert(id.to_owned(), format!("{error:#}"));
        Ok(())
    })?;
    library.weights = super::brain::REAL;
    let ids: HashMap<&str, usize> = library
        .cards
        .iter()
        .enumerate()
        .map(|(i, c)| (c.key.as_str(), i))
        .collect();
    let reports = found
        .into_iter()
        .map(|(printed, unread)| {
            let key = printed.id.clone();
            let i = ids[key.as_str()];
            let card = &library.cards[i];
            let unread = unread.or_else(|| broken.remove(&key));
            let idle = card.play.is_empty() && card.trap.is_none() && card.overload == 0;
            let cover = match (&unread, card.kind) {
                (None, _) => Cover::Full,
                (Some(_), Kind::Spell) if idle => Cover::None,
                _ => Cover::Part,
            };
            let id = CardId(i as u16);
            let (number, set) = (printed.dbf_id, printed.set.clone());
            let report = Report {
                id,
                cover,
                unread,
                number,
                set,
            };
            (key, report)
        })
        .collect();
    let heroes = file.iter().filter(|c| c.kind == "HERO" && c.dbf_id > 0);
    let heroes = heroes.map(|c| (c.dbf_id, c.card_class.clone())).collect();
    let mut out = Imported {
        library,
        reports,
        heroes,
    };
    for list in lists {
        let cards: Vec<String> = list
            .cards
            .iter()
            .flat_map(|(id, n)| std::iter::repeat_n(id.clone(), (*n).into()))
            .collect();
        // A file from another year may lack some of these cards.
        if let Ok(mut deck) = out.deck(&list.name, &list.hero, &cards) {
            (deck.key, deck.blurb) = (list.id, list.blurb);
            out.library.decks.push(deck);
        }
    }
    Ok(out)
}

impl Imported {
    pub fn power(&self, hero: &str) -> Option<CardId> {
        self.library.find(&format!("power_{}", hero.to_lowercase()))
    }

    /// A deck of the file's cards for one class.
    pub fn deck(&self, name: &str, hero: &str, cards: &[String]) -> Result<Deck> {
        let class = class(hero);
        ensure!(class != 0, "Unknown class {hero}");
        ensure!(
            (15..=DECK).contains(&cards.len()),
            "A deck needs between 15 and {DECK} cards"
        );
        let power = self.power(hero).context("No hero power")?;
        let mut list = vec![];
        for key in cards {
            let report = self.reports.get(key);
            let report = report.with_context(|| format!("The card file has no {key}"))?;
            let card = &self.library[report.id];
            ensure!(
                report.cover != Cover::None,
                "The duel can't play {} yet",
                card.name
            );
            list.push(report.id);
        }
        Ok(Deck {
            key: name.to_lowercase(),
            name: name.into(),
            blurb: String::new(),
            power,
            era: list.iter().fold(0, |sum, id| sum | self.library[*id].era),
            cards: list,
            class,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::duel::text::describe;

    // Made-up cards in the format and wording of a real card file.
    fn sample() -> Imported {
        import(include_str!("../../cards/test-file.json")).unwrap()
    }

    #[test]
    fn printed_text_becomes_rules_and_the_rest_is_reported() {
        let file = sample();
        let played = |id: &str| {
            let report = &file.reports[id];
            (
                report.cover,
                describe(&file.library, &file.library[report.id]),
            )
        };
        let full = |text: &str| (Cover::Full, text.to_owned());
        assert_eq!(played("S1"), full("Guard."));
        assert_eq!(played("S2"), full(""));
        assert_eq!(
            played("S3"),
            full("Play: Give a friendly Beast +1/+2 and Guard.")
        );
        assert_eq!(
            played("S4"),
            full("Deal 3 damage to a unit. If it dies, draw a card.")
        );
        assert_eq!(
            played("S5"),
            full("Deal 2 damage to all enemy units. Freeze all enemy units.")
        );
        assert_eq!(
            played("S6"),
            full("Secret: When your hero is attacked, summon two 1/2 Newts with Guard.")
        );
        assert_eq!(
            played("S7"),
            full("Death: Give a random friendly unit +2 attack.")
        );
        assert_eq!(
            played("S10"),
            full("Play: Choose one: restore 4 health to a character, or give this unit +3 attack.")
        );
        // Half a card is still a body. A spell without effect is nothing.
        assert_eq!(
            played("S8"),
            (
                Cover::Part,
                "At the end of your turn, draw a card.".to_owned()
            )
        );
        assert_eq!(played("S9").0, Cover::None);
        assert_eq!(
            file.reports["S9"].unread.as_deref(),
            Some("Nobody knows what this does .")
        );
        assert!(!file.reports.contains_key("H1"));
    }

    #[test]
    fn decks_need_a_class_enough_cards_and_text_that_plays() {
        let file = sample();
        let cards = |id: &str| vec![id.to_owned(); 20];
        let deck = file.deck("Mine", "HUNTER", &cards("S2")).unwrap();
        assert_eq!(file.library[deck.power].key, "power_hunter");
        assert_eq!(hero(deck.class), Some("HUNTER"));
        for (class, ids, reason) in [
            ("FISH", cards("S2"), "Unknown class"),
            ("HUNTER", cards("S9"), "can't play Fog"),
            ("HUNTER", cards("S0"), "has no S0"),
            ("HUNTER", vec!["S2".into()], "between 15"),
        ] {
            let error = file.deck("Mine", class, &ids).unwrap_err().to_string();
            assert!(error.contains(reason), "{error}");
        }
    }
}
