use crate::{
    belief::{Field, Variant},
    catalog::{Catalog, Class, PoolCard, Profile, Stats},
    engine::{Pools, SCRIPTED},
    import, report,
    request::Request,
    selfplay, table,
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::Read,
};

/// An immutable experiment. Parses the library and list priors once, then
/// evaluates as many independent JSON requests as needed.
pub struct Study {
    pub(crate) cat: Catalog,
    pub(crate) field: Field,
    pub(crate) pools: Pools,
    pub(crate) hero: Class,
    build: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Deck {
    #[serde(default)]
    name: String,
    hero: Class,
    cards: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lists {
    build: Option<u32>,
    us: Deck,
    opponents: Vec<Deck>,
    #[serde(default)]
    shares: BTreeMap<String, f64>,
    #[serde(default)]
    companions: Vec<Stats>,
    #[serde(default)]
    profiles: HashMap<String, Profile>,
    include: Option<HashSet<String>>,
}

impl Study {
    /// Load a user's existing benchmark directory. Never written by the engine.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn benchmark(root: &std::path::Path) -> Result<Self> {
        let cat = Catalog::load(root)?;
        let field = Field::load(root, &cat)?;
        let pools = Pools::new(&cat);
        Ok(Self {
            cat,
            field,
            pools,
            hero: Class::Druid,
            build: None,
        })
    }

    /// A versioned, mechanical archive from import::import and separate lists.
    pub fn from_archive(archive: impl Read, lists: impl Read) -> Result<Self> {
        let (build, records) = import::load(archive)?;
        Self::from_records(records, build, serde_json::from_reader(lists)?)
    }

    fn from_records(mut records: Vec<PoolCard>, build: u32, lists: Lists) -> Result<Self> {
        if let Some(expected) = lists.build {
            ensure!(
                expected == build,
                "Deck file requires build {expected}, loaded {build}"
            );
        }
        if let Some(include) = lists.include {
            records.retain(|c| include.contains(c.id()));
            ensure!(
                records.len() == include.len(),
                "Some included IDs are absent from this build"
            );
        }
        let hero = lists.us.hero;
        ensure!(!lists.us.cards.is_empty(), "Supply our starting list");
        // A companion can occur in an explicit deck, but must never become a
        // random collectible simply because the study supplied its stats.
        for c in &lists.companions {
            c.validate_tags().context("Checking companion card")?;
        }
        let companions = lists.companions.into_iter().map(PoolCard::from).collect();
        let cat = Catalog::from_records(records, companions, lists.profiles, &lists.us.cards)?;
        let variants = lists
            .opponents
            .into_iter()
            .map(|list| {
                ensure!(
                    !list.name.trim().is_empty() && !list.cards.is_empty(),
                    "Supply a name and cards for each opponent"
                );
                let cards = list
                    .cards
                    .iter()
                    .map(|key| {
                        cat.exact(key)
                            .with_context(|| format!("Unknown opponent ID {key}"))
                    })
                    .collect::<Result<_>>()?;
                Ok(Variant {
                    name: list.name,
                    hero: list.hero,
                    cards,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            field: Field::from_variants(variants, lists.shares)?,
            pools: Pools::new(&cat),
            cat,
            hero,
            build: Some(build),
        })
    }

    /// Cards whose own rules are part of the engine. Others need a profile.
    pub fn scripted() -> &'static [&'static str] {
        SCRIPTED
    }

    pub fn info(&self) -> Value {
        let mut grades = std::collections::BTreeMap::new();
        for (_, c) in self
            .cat
            .iter()
            .filter(|(k, _)| *k != self.cat.token && *k != self.cat.coin)
        {
            *grades
                .entry(format!("{:?}", c.profile.grade).to_lowercase())
                .or_insert(0usize) += 1;
        }
        json!({"build":self.build,"cards":self.cat.iter().count()-2,"profile_grades":grades,
            "hero":self.hero,"deck_size":self.cat.chef.len(),"opponents":self.field.variants.len()})
    }

    /// No state is carried between calls. All private information is re-dealt.
    pub fn run(&self, request: Value) -> Result<Value> {
        if request.get("selfplay").is_some() {
            return selfplay::run(self, serde_json::from_value(request)?);
        }
        if request.get("scenario").is_some() {
            return table::scenario(self, &serde_json::from_value(request)?);
        }
        let q: Request = serde_json::from_value(request)?;
        if q.turn.is_none() {
            ensure!(
                q.lines.is_none(),
                "A line comparison requires a position and turn"
            );
            return report::read(self, &q);
        }
        if q.explore {
            return table::explore(self, &q);
        }
        report::compare(self, &q)
    }

    pub(crate) fn opponents(
        &self,
        vs: Option<Class>,
        family: Option<&str>,
    ) -> Result<Vec<&Variant>> {
        let lists: Vec<_> = (self.field.variants.iter())
            .filter(|v| {
                vs.is_none_or(|hero| v.hero == hero) && family.is_none_or(|name| v.name == name)
            })
            .collect();
        ensure!(!lists.is_empty(), "No matching opponents");
        Ok(lists)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versioned_lists_keep_companions_out_of_generation_and_weight_opponents() -> Result<()> {
        let archive =
            br#"{"schema":1,"build":24,"cards":[{"id":"COMMON","type":"MINION","cost":8}]}"#;
        let mut lists = json!({
          "build":24,
          "us":{"hero":"Warrior","cards":["BONUS"]},
          "opponents":[{"name":"Deep","hero":"Priest","cards":["COMMON"]},
                       {"name":"Shallow","hero":"Priest","cards":["BONUS"]}],
          "shares":{"Deep":3,"Shallow":1},
          "profiles":{"COMMON":{"grade":"base","poolTags":{"OLD_GOD":1}}},
          "companions":[{"id":"BONUS","type":"MINION","cost":8}]
        });
        let load = |lists: &Value| Study::from_archive(&archive[..], lists.to_string().as_bytes());
        let study = load(&lists)?;
        assert_eq!(study.info()["cards"], 2);
        assert!(study.cat[study.cat.resolve("COMMON")?].old_god);
        assert_eq!(study.pools.giants, vec![study.cat.resolve("COMMON")?]);
        let prior = study.run(json!({"vs":"Priest","n":1,"watch":["BONUS"]}))?;
        assert_eq!(prior["watch"][0]["hand"], 0.25);
        lists["build"] = json!(25);
        assert!(load(&lists).is_err());
        Ok(())
    }
}
