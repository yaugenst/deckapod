//! Offline projection of a local HearthstoneJSON array into a versioned pool.
//!
//! Includes collectible minions, spells, weapons, heroes and locations across
//! all sets except HERO_SKINS. Noncollectible tokens and alternate types are
//! excluded. The build is supplied by the caller. No rotation, deck legality,
//! special costs or effects are inferred. Absent costs/resources default to
//! zero/mana. Importing mechanics does not implement their effects.
//!
//! The wire format stores only IDs, typed stats, classes, races and mechanical
//! tags. Display names, rules text, artwork references and other source fields
//! are discarded. The importer does no network or client I/O.

use std::{
    collections::HashSet,
    fmt,
    io::{BufReader, BufWriter, Read, Write},
};

use anyhow::{Context, Result, ensure};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{Error, SeqAccess, Visitor},
};
use serde_json::Value;

use crate::catalog::{Kind, PoolCard, Stats};

const SCHEMA: u32 = 1;

#[derive(Deserialize, Serialize)]
struct Archive {
    schema: u32,
    build: u32,
    cards: Vec<Stats>,
}

impl Archive {
    fn validate(&self, rows: impl IntoIterator<Item = usize>) -> Result<()> {
        ensure!(
            self.schema == SCHEMA,
            "unsupported pool schema {}",
            self.schema
        );
        ensure!(self.build > 0, "a positive build number is required");
        ensure!(!self.cards.is_empty(), "no supported collectible cards");
        let mut ids = HashSet::new();
        for (card, row) in self.cards.iter().zip(rows) {
            ensure!(ids.insert(&card.id), "row {row}: duplicate ID {}", card.id);
            card.validate_tags().with_context(|| format!("row {row}"))?;
        }
        Ok(())
    }
}

impl Stats {
    pub(crate) fn validate_tags(&self) -> Result<()> {
        for key in std::iter::once(&self.id)
            .chain(&self.mechanics)
            .chain(&self.classes)
            .chain(&self.races)
        {
            ensure!(
                !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
                "expected an ID or mechanical tag"
            );
        }
        Ok(())
    }
}

// Only the current raw object lives alongside the projected mechanical records.
struct Collectibles;

impl<'de> Visitor<'de> for Collectibles {
    type Value = (Vec<Stats>, Vec<usize>);

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a HearthstoneJSON array")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut source: A) -> Result<Self::Value, A::Error> {
        let mut cards = Vec::new();
        let mut rows = Vec::new();
        for i in 1.. {
            let Some(mut row) = source
                .next_element::<Value>()
                .map_err(|e| A::Error::custom(format!("source row {i}: {e}")))?
            else {
                break;
            };
            if row["collectible"] != true
                || row["set"] == "HERO_SKINS"
                || Kind::deserialize(&row["type"]).is_err()
            {
                continue;
            }
            for (many, one) in [("classes", "cardClass"), ("races", "race")] {
                if (row[many].is_null() || row[many].as_array().is_some_and(Vec::is_empty))
                    && !row[one].is_null()
                {
                    row[many] = Value::Array(vec![row[one].take()]);
                }
            }
            let card = serde_json::from_value(row)
                .map_err(|e| A::Error::custom(format!("source row {i}: {e}")))?;
            cards.push(card);
            rows.push(i);
        }
        Ok((cards, rows))
    }
}

/// Write a schema-versioned pool from an unmodified local JSON array.
pub fn import(build: u32, input: impl Read, output: impl Write) -> Result<()> {
    let mut input = serde_json::Deserializer::from_reader(BufReader::new(input));
    let (cards, rows) = input.deserialize_seq(Collectibles)?;
    input.end()?;
    let pool = Archive {
        schema: SCHEMA,
        build,
        cards,
    };
    pool.validate(rows)?;
    let mut writer = BufWriter::new(output);
    serde_json::to_writer(&mut writer, &pool)?;
    writer.flush()?;
    Ok(())
}

pub(crate) fn load(input: impl Read) -> Result<(u32, Vec<PoolCard>)> {
    let pool: Archive =
        serde_json::from_reader(BufReader::new(input)).context("reading imported pool")?;
    pool.validate(1..)?;
    Ok((
        pool.build,
        pool.cards.into_iter().map(PoolCard::from).collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Catalog, Class, Grade, Tags};

    #[test]
    fn projects_only_mechanical_data() -> Result<()> {
        let input = br#"[
            {"collectible":true,"id":"A_1","type":"MINION","cardClass":"MAGE","race":"BEAST",
             "attack":2,"health":3,"cost":2,"mechanics":["TAUNT"],"runeCost":{"blood":1,"frost":2},
             "name":"private","text":"private","art":"private","tags":{"extra":"private","OLD_GOD":1}},
            {"collectible":true,"id":"B","type":"WEAPON","classes":["SHAMAN","DRUID"],"cardClass":"ROGUE",
             "health":4,"durability":0,"races":["DRAGON"],"race":"BEAST"},
            {"collectible":true,"type":"HERO","set":"HERO_SKINS"},
            {"collectible":true,"type":"OTHER"},
            {"type":"SPELL","collectible":false}
        ]"#;
        let mut out = Vec::new();
        import(42, &input[..], &mut out)?;
        assert!(!std::str::from_utf8(&out)?.contains("private"));
        let json: Value = serde_json::from_slice(&out)?;
        assert_eq!(json["cards"][0]["runeCost"]["frost"], 2);
        let (build, cards) = load(&out[..])?;
        assert_eq!((build, cards.len()), (42, 2));
        let cat = Catalog::from_records(cards, vec![], Default::default(), &[])?;
        let a = &cat[cat.resolve("A_1")?];
        assert_eq!(a.name, "A_1");
        assert_eq!((a.cost, a.attack, a.health, a.blood), (2, 2, 3, 1));
        assert_eq!(a.profile.grade, Grade::Omitted);
        assert!(a.allowed(Class::Mage) && !a.allowed(Class::Priest));
        assert!(a.beast && a.old_god && a.tags == Tags::TAUNT);
        let b = &cat[cat.resolve("B")?];
        assert!(b.allowed(Class::Shaman) && b.allowed(Class::Druid) && !b.allowed(Class::Rogue));
        assert!(b.dragon && !b.beast);
        assert_eq!(b.health, 4);
        Ok(())
    }

    #[test]
    fn errors_keep_original_one_based_rows_after_filtering() {
        let valid = r#"{"id":"A","type":"SPELL","collectible":true}"#;
        for bad in [
            valid, // duplicate ID
            r#"{"type":"SPELL","collectible":true}"#,
            r#"{"id":"two words","type":"SPELL","collectible":true}"#,
            r#"{"id":}"#,
        ] {
            let input = format!("[{{}}, {valid}, {bad}]");
            let mut out = Vec::new();
            let err = import(1, input.as_bytes(), &mut out).unwrap_err();
            assert!(err.to_string().contains("row 3"), "{err}");
            assert!(out.is_empty());
        }
        let trailing = format!("[{valid}] []");
        assert!(import(1, trailing.as_bytes(), Vec::new()).is_err());
    }

    #[test]
    fn rejects_invalid_archives() {
        let record = r#"{"id":"A","type":"SPELL","collectible":true}"#;
        assert!(import(0, format!("[{record}]").as_bytes(), Vec::new()).is_err());
        assert!(import(1, format!("[{record},{record}]").as_bytes(), Vec::new()).is_err());
        assert!(import(1, "[]".as_bytes(), Vec::new()).is_err());
        let unsupported = format!(r#"{{"build":1,"schema":2,"cards":[{record}]}}"#);
        assert!(load(unsupported.as_bytes()).is_err());
    }
}
