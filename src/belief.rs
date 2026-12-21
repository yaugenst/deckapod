//! Opponent lists conditioned only on public evidence. Each spent copy is
//! treated like a uniform draw, ignoring the opponent's choice of when to play it.
use crate::catalog::{CardId, Catalog, Class, Kind};
use anyhow::{Context, Result, ensure};
use rand::{
    Rng,
    seq::{IndexedRandom, SliceRandom},
};
#[cfg(not(target_arch = "wasm32"))]
use serde::Deserialize;
use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::Path};

pub struct Field {
    pub variants: Vec<Variant>,
    shares: BTreeMap<String, f64>,
}

pub struct Variant {
    pub name: String,
    pub hero: Class,
    pub cards: Vec<CardId>,
}

pub struct Belief {
    /// Zero if only approximate lists survived.
    pub matches: usize,
    pub warnings: Vec<String>,
    pub families: BTreeMap<String, f64>,
    pools: Vec<(Pool, f64)>,
}

// A cue tests starting membership without using up an observed card.
#[derive(PartialEq)]
enum Cue {
    Card(CardId),
    Zee,
    Mug,
}

impl Cue {
    fn parse(cat: &Catalog, text: &str) -> Result<Self> {
        let key: String = text.chars().filter(char::is_ascii_alphanumeric).collect();
        Ok(match key.to_ascii_lowercase().as_str() {
            "zeesmight" => Self::Zee,
            "mugsmagic" => Self::Mug,
            _ => Self::Card(cat.resolve(text)?),
        })
    }

    fn present(&self, cat: &Catalog, cards: &[CardId]) -> bool {
        let forbidden = match self {
            Self::Card(id) => return cards.contains(id),
            Self::Zee => Kind::Spell,
            Self::Mug => Kind::Minion,
        };
        cards.iter().any(|&id| cat[id].key == "JAIL_800")
            && cards
                .iter()
                .all(|&id| cat[id].key == "JAIL_800" || cat[id].kind != forbidden)
    }
}

struct Pool {
    fixed: Vec<CardId>,
    // Azalina copies a uniform subset of the original Chef deck.
    source: Vec<CardId>,
    slots: usize,
    // For an off-list card, assume it replaced a random unknown card.
    replaced: usize,
}

fn copies(cards: &[CardId], id: CardId) -> usize {
    cards.iter().filter(|&&c| c == id).count()
}

fn choose(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    (1..=k.min(n - k)).fold(1.0, |v, i| v * (n + 1 - i) as f64 / i as f64)
}

impl Pool {
    fn opening(cat: &Catalog, cards: &[CardId]) -> Result<Self> {
        let has = |key: &str| cards.iter().any(|&id| cat[id].key == key);
        let fixed = crate::opening::composition(cat, cards)?;
        let (source, slots) = if has("JAIL_430") {
            ensure!(
                cat.chef.len() >= 20,
                "Azalina requires at least 20 source cards."
            );
            (cat.chef.clone(), 20)
        } else {
            (vec![], 0)
        };
        Ok(Self {
            fixed,
            source,
            slots,
            replaced: 0,
        })
    }

    fn remaining(&self) -> usize {
        (self.fixed.len() + self.slots).saturating_sub(self.replaced)
    }

    /// Expected copies before removing one. Zero signals a conflicting clue.
    fn spend(&mut self, id: CardId) -> f64 {
        if let Some(i) = self.fixed.iter().position(|&c| c == id) {
            self.fixed.swap_remove(i);
            return (1 + copies(&self.fixed, id)) as f64;
        }
        if self.slots > 0
            && let Some(i) = self.source.iter().position(|&c| c == id)
        {
            let count = self.slots * copies(&self.source, id);
            let expected = count as f64 / self.source.len() as f64;
            self.source.swap_remove(i);
            self.slots -= 1;
            return expected;
        }
        self.replaced += 1;
        0.0
    }

    fn chance(&self, id: CardId, n: usize) -> f64 {
        let n = n.min(self.remaining());
        let size = self.fixed.len() + self.slots;
        let fixed = copies(&self.fixed, id);
        let source = copies(&self.source, id);
        let total = choose(size, n);
        let hit = |count| 1.0 - choose(size - count, n) / total;
        if source == 0 {
            return hit(fixed);
        }
        // Average over the possible number of copies in the hidden subset.
        (0..=source.min(self.slots))
            .map(|k| {
                choose(source, k)
                    * choose(self.source.len() - source, self.slots - k)
                    * hit(fixed + k)
            })
            .sum::<f64>()
            / choose(self.source.len(), self.slots)
    }
}

impl Field {
    /// Each family's prior support is divided among its lists.
    pub fn from_variants(variants: Vec<Variant>, shares: BTreeMap<String, f64>) -> Result<Self> {
        ensure!(!variants.is_empty(), "Supply at least one opponent list.");
        ensure!(
            shares.values().all(|&s| s.is_finite() && s > 0.),
            "Family shares must be positive."
        );
        Ok(Self { variants, shares })
    }

    /// Load the optional private benchmark's local deck and family metadata.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(root: &Path, cat: &Catalog) -> Result<Self> {
        #[derive(Deserialize)]
        struct Share {
            name: String,
            prevalence: f64,
        }
        #[derive(Deserialize)]
        struct List {
            name: String,
            hero: Class,
            cards: Vec<String>,
        }
        #[derive(Deserialize)]
        struct Meta {
            lists: Vec<List>,
        }

        let data = root.join("meta");
        let shares: Vec<Share> = serde_json::from_slice(&fs::read(data.join("opponents.json"))?)?;
        let meta: Meta = serde_json::from_slice(&fs::read(data.join("variants.json"))?)?;
        let mut variants = Vec::with_capacity(meta.lists.len());
        for row in meta.lists {
            variants.push(Variant {
                name: row.name,
                hero: row.hero,
                cards: row
                    .cards
                    .iter()
                    .map(|s| cat.resolve(s))
                    .collect::<Result<_>>()?,
            });
        }
        Self::from_variants(
            variants,
            shares.into_iter().map(|s| (s.name, s.prevalence)).collect(),
        )
    }

    pub fn infer(
        &self,
        cat: &Catalog,
        hero: Class,
        seen: &[CardId],
        cues: &[String],
        size: Option<usize>,
    ) -> Result<Belief> {
        ensure!(size != Some(0), "Use a positive starting deck size.");
        let mut evidence = vec![];
        for cue in cues {
            let item = (
                Cue::parse(cat, cue.strip_prefix('!').unwrap_or(cue))?,
                !cue.starts_with('!'),
            );
            if !evidence.contains(&item) {
                evidence.push(item);
            }
        }
        let mut warnings = vec![];
        if seen.is_empty() && cues.is_empty() && size.is_none() {
            warnings.push("Class prior only. No identifying clues yet.".into());
        }
        let lists = self.variants.iter().filter(|v| v.hero == hero);
        let mut counts = BTreeMap::new();
        for row in lists.clone() {
            *counts.entry(&row.name).or_insert(0.) += 1.;
        }
        let fallback = self.shares.values().copied().reduce(f64::min).unwrap_or(1.);
        let mut best = usize::MAX;
        let mut candidates = vec![];
        for row in lists {
            let mut pool = Pool::opening(cat, &row.cards)?;
            let mut misses = usize::from(size.is_some_and(|s| s != pool.remaining()));
            for (cue, expected) in &evidence {
                misses += usize::from(cue.present(cat, &row.cards) != *expected);
            }
            let mut weight =
                self.shares.get(&row.name).copied().unwrap_or(fallback) / counts[&row.name];
            for &id in seen {
                weight /= pool.remaining().max(1) as f64;
                let count = pool.spend(id);
                if count == 0.0 {
                    misses += 1;
                } else {
                    weight *= count;
                }
            }
            if misses < best {
                best = misses;
                candidates.clear();
            }
            if misses == best {
                candidates.push((row, pool, weight));
            }
        }
        let total: f64 = candidates.iter().map(|(_, _, w)| w).sum();
        ensure!(total > 0.0, "No opponent candidates for {hero:?}");
        if best != 0 {
            warnings.push(format!("No exact list. Closest lists miss {best} observation(s). Check copies and generation."));
        }
        if candidates
            .iter()
            .any(|(row, _, _)| row.cards.iter().any(|&k| cat[k].key == "JAIL_397"))
            || seen.iter().any(|&k| cat[k].key == "JAIL_397")
        {
            warnings.push("Beatrix sideboard unknown. Using Battle Vicar as a scenario.".into());
        }
        let matches = if best == 0 { candidates.len() } else { 0 };
        let mut families = BTreeMap::new();
        let mut pools = Vec::with_capacity(candidates.len());
        for (row, pool, weight) in candidates {
            *families.entry(row.name.clone()).or_default() += weight / total;
            pools.push((pool, weight / total));
        }
        Ok(Belief {
            matches,
            warnings,
            families,
            pools,
        })
    }
}

impl Belief {
    /// At least one copy in the specified number of unknown natural hand slots.
    pub fn chance(&self, card: CardId, slots: usize) -> f64 {
        self.pools
            .iter()
            .map(|(pool, w)| pool.chance(card, slots) * w)
            .sum::<f64>()
            .clamp(0.0, 1.0)
    }

    /// Draw a candidate consistent with hand size. The next deck draw is pop().
    /// The family label stays private to this estimator.
    pub fn sample(&self, rng: &mut impl Rng, n: usize) -> Result<(Vec<CardId>, Vec<CardId>)> {
        let mut eligible = self.pools.iter().filter(|(pool, _)| pool.remaining() >= n);
        let total: f64 = eligible.clone().map(|(_, w)| w).sum();
        ensure!(
            total > 0.0,
            "More natural cards in hand than left in any matching list."
        );
        let draw = rng.random_range(0.0..total);
        let mut running = 0.0;
        let (pool, _) = eligible
            .find(|(_, w)| {
                running += w;
                running > draw
            })
            .context("No candidate sampled")?;
        let mut deck = pool.fixed.clone();
        if pool.slots > 0 {
            deck.extend(pool.source.choose_multiple(rng, pool.slots).copied());
        }
        deck.shuffle(rng);
        deck.truncate(pool.remaining());
        let hand = deck.split_off(deck.len() - n);
        Ok((hand, deck))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn small_field_without_external_data() -> Result<()> {
        let standard = serde_json::from_value(serde_json::json!([
            {"id":"A", "name":"Sprout", "type":"MINION"},
            {"id":"B", "name":"Rain", "type":"SPELL"},
            {"id":"C", "name":"Pebble", "type":"MINION"},
            {"id":"JAIL_430", "name":"Copy effect", "type":"MINION"}
        ]))?;
        let cat = Catalog::from_records(
            standard,
            vec![],
            Default::default(),
            &["A".into(), "B".into()],
        )?;
        let a = cat.resolve("A")?;
        let b = cat.resolve("B")?;
        let c = cat.resolve("C")?;
        let list = |name: &str, cards| Variant {
            name: name.into(),
            hero: Class::Mage,
            cards,
        };
        let field = Field::from_variants(
            vec![
                list("Garden", vec![a, a, b]),
                list("Garden", vec![a, b, b]),
                list("Storm", vec![b, b, b]),
                Variant {
                    hero: Class::Druid,
                    ..list("Storm", vec![b])
                },
            ],
            BTreeMap::new(),
        )?;
        let infer = |seen: &[CardId]| field.infer(&cat, Class::Mage, seen, &[], Some(3));
        let prior = infer(&[])?;
        assert_eq!(prior.matches, 3);
        assert_eq!(prior.families["Garden"], 0.5);
        assert!((prior.chance(a, 2) - 5. / 12.).abs() < 1e-12);
        let posterior = infer(&[b])?;
        assert!((posterior.families["Garden"] - 1. / 3.).abs() < 1e-12);
        assert!((posterior.chance(a, 1) - 2. / 9.).abs() < 1e-12);
        let off_list = infer(&[c])?;
        assert_eq!(off_list.matches, 0);
        assert!(!off_list.warnings.is_empty());
        let mut rng = StdRng::seed_from_u64(116);
        let (hand, deck) = off_list.sample(&mut rng, 1)?;
        assert_eq!((hand.len(), deck.len()), (1, 1));
        assert!(off_list.sample(&mut rng, 3).is_err());
        assert!(Pool::opening(&cat, &[cat.resolve("JAIL_430")?]).is_err());
        Ok(())
    }

    fn setup() -> Result<(Catalog, Field)> {
        let root = crate::data_root();
        let cat = Catalog::load(&root)?;
        let field = Field::load(&root, &cat)?;
        Ok((cat, field))
    }

    #[test]
    #[ignore = "requires local benchmark data"]
    fn recorded_reads_match_python() -> Result<()> {
        let (cat, field) = setup()?;
        assert_eq!(field.variants.len(), 130);
        let ledger = fs::read_to_string(crate::data_root().join("play/games.jsonl"))?;
        let mut reads = 0;
        // Restrict this regression to the frozen first six advisor games.
        for line in ledger.lines().skip(33).take(6) {
            let game: serde_json::Value = serde_json::from_str(line)?;
            for d in game["decisions"].as_array().unwrap() {
                let q = &d["q"];
                let hero = serde_json::from_value(q["vs"].clone())?;
                let seen = q["seen"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|s| cat.resolve(s.as_str().unwrap()))
                    .collect::<Result<Vec<_>>>()?;
                let cues: Vec<String> = serde_json::from_value(
                    q.get("cues")
                        .cloned()
                        .unwrap_or_else(|| serde_json::json!([])),
                )?;
                let size = q["size"].as_u64().map(|n| n as usize);
                let b = field.infer(&cat, hero, &seen, &cues, size)?;
                assert_eq!(b.matches, d["matches"].as_u64().unwrap() as usize);
                let expected = d["families"].as_object().unwrap();
                assert_eq!(b.families.len(), expected.len());
                for (name, p) in expected {
                    assert!((b.families[name] - p.as_f64().unwrap()).abs() < 1e-12);
                }
                reads += 1;
            }
        }
        assert_eq!(reads, 38);
        Ok(())
    }

    #[test]
    #[ignore = "requires local benchmark data"]
    fn starting_effects_and_spent_copies() -> Result<()> {
        let (cat, field) = setup()?;
        let mut rng = StdRng::seed_from_u64(72);
        let cue = |class, text: &str| field.infer(&cat, class, &[], &[text.to_owned()], None);
        assert_eq!(cue(Class::Shaman, "Zee's Might")?.matches, 14);
        assert!((cue(Class::Shaman, "Mug’s Magic")?.families["Mug Shaman"] - 1.).abs() < 1e-12);
        assert_eq!(cue(Class::Druid, "!Chef Neth’rek")?.matches, 10);
        let b = cue(Class::Paladin, "Commander Beatrix")?;
        assert!(!b.warnings.is_empty());
        assert_eq!(
            copies(&b.sample(&mut rng, 0)?.1, cat.resolve("CORE_ONY_022")?),
            10
        );
        let b = cue(Class::DemonHunter, "Broxigar")?;
        let (hand, deck) = b.sample(&mut rng, 4)?;
        assert_eq!(hand.len() + deck.len(), 29);
        assert!(
            !hand
                .iter()
                .chain(&deck)
                .any(|&id| cat[id].key == "TIME_020")
        );
        let fiend = cat.resolve("Bloodfiend")?;
        for spent in 0..=2 {
            let b = field.infer(
                &cat,
                Class::DeathKnight,
                &vec![fiend; spent],
                &["Bloodfiend".into()],
                None,
            )?;
            assert!((b.chance(fiend, 1) - (2 - spent) as f64 / (30 - spent) as f64).abs() < 1e-12);
            let (hand, deck) = b.sample(&mut rng, 5)?;
            assert_eq!(copies(&hand, fiend) + copies(&deck, fiend), 2 - spent);
            assert_eq!(hand.len() + deck.len(), 30 - spent);
            assert!(b.sample(&mut rng, 31 - spent).is_err());
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires local benchmark data"]
    fn copied_subset_matches_sampling() -> Result<()> {
        let (cat, field) = setup()?;
        let titan = cat.resolve("Titan Sized")?;
        let infer = |seen: &[CardId]| field.infer(&cat, Class::Priest, seen, &[], Some(40));
        let b = infer(&[])?;
        assert_eq!(b.matches, 7);
        assert!((b.chance(titan, 1) - (20. / 40.) * (2. / 30.)).abs() < 1e-12);
        assert!((infer(&[titan])?.chance(titan, 1) - 19. / 39. / 29.).abs() < 1e-12);
        assert_eq!(infer(&[titan, titan])?.chance(titan, 40), 0.0);
        let mut rng = StdRng::seed_from_u64(1914);
        let mut hits = 0;
        for _ in 0..5000 {
            let (hand, mut deck) = b.sample(&mut rng, 5)?;
            assert_eq!(deck.len(), 35);
            hits += i32::from(hand.contains(&titan) || deck.pop() == Some(titan));
        }
        assert!((hits as f64 / 5000.0 - b.chance(titan, 6)).abs() < 0.02);
        Ok(())
    }
}
