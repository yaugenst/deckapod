//! Initial lists and opening decisions for seeded, paired self-play.
use crate::{
    catalog::{CardId, Catalog, Class, Definitions},
    engine::{Fidelity, World},
    state::{BOTH, Card, Health, Mana, Side},
};
use anyhow::{Result, ensure};
use rand::{
    Rng, RngCore, SeedableRng,
    rngs::StdRng,
    seq::{IndexedRandom, SliceRandom},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Keep {
    Curve,
    All,
    Engine,
}

/// Decide using only the offer, seat (offer length), and opposing class.
/// The returned positions are zero-based, including for duplicate cards.
pub(crate) fn keep_slots(cat: &Definitions, offer: &[CardId], vs: Class, keep: Keep) -> Vec<usize> {
    if keep == Keep::All {
        return (0..offer.len()).collect();
    }
    let has = |key: &str| offer.iter().any(|&id| cat[id].key == key);
    let titan = has("BE_208");
    let mut priority = ["CATA_130", "JAIL_202", "EDR_849", "BE_193"];
    if matches!(
        vs,
        Class::Shaman | Class::Hunter | Class::DemonHunter | Class::Paladin
    ) {
        priority = ["JAIL_202", "CATA_130", "BE_193", "EDR_849"];
    }
    let one = priority.into_iter().find(|key| has(key));
    let support = titan || one.is_some();
    let mut slots = Vec::new();
    for (i, &id) in offer.iter().enumerate() {
        let d = &cat[id];
        let key = d.key.as_str();
        let unique = !offer[..i].contains(&id);
        let wanted = match key {
            "BE_208" => true,
            "CATA_130" | "JAIL_202" | "EDR_849" | "BE_193" | "TLC_603" => {
                unique && (titan || one == Some(key))
            }
            "TLC_EVENT_400" => unique && support,
            "JAIL_EVENT_100" => unique && (support || offer.len() == 4 || keep == Keep::Engine),
            "CORE_EDR_004_2026" => unique && (support || keep == Keep::Engine),
            "TIME_701" | "TIME_702" | "CATA_136" => false,
            // Generic curve heuristic for cards outside the specialized offer.
            _ => d.quest || d.cost < 3,
        };
        if wanted {
            slots.push(i);
        }
    }
    slots
}

/// Deterministic part of a starting list. Shared with belief conditioning.
/// Cards arriving from the other deck are handled separately.
pub(crate) fn composition(cat: &Catalog, cards: &[CardId]) -> Result<Vec<CardId>> {
    let has = |key: &str| cards.iter().any(|&id| cat[id].key == key);
    let mut fixed = cards.to_vec();
    if has("JAIL_384") {
        fixed.extend(
            cards
                .iter()
                .copied()
                .filter(|&id| cat[id].elite && cat[id].key != "JAIL_384"),
        );
    }
    if has("JAIL_397") {
        fixed.extend(std::iter::repeat_n(cat.resolve("CORE_ONY_022")?, 10));
    }
    for key in ["TIME_875t", "TIME_020"] {
        if let Some(i) = fixed.iter().position(|&id| cat[id].key == key) {
            fixed.swap_remove(i);
        }
    }
    Ok(fixed)
}

/// On a fresh world, deal both hands and set the opening side. The first
/// ordinary draw and mana gain belong to the caller's first World::begin.
pub(crate) fn setup(
    w: &mut World<'_>,
    ours: &[CardId],
    theirs: &[CardId],
    first: Side,
    seed: u64,
    keep: Keep,
) -> Result<()> {
    let cat = w.cat;
    let lists = [ours, theirs];
    let has = |s: Side, key: &str| lists[s as usize].iter().any(|&id| cat[id].key == key);
    w.side = if has(first, "JAIL_504") && !has(first.other(), "JAIL_504") {
        first.other()
    } else {
        first
    };
    // Independent streams preserve the opponent's opening and effect RNG
    // even when different policies replace different numbers of cards.
    let mut streams = StdRng::seed_from_u64(seed);
    w.seed(streams.next_u64());
    for side in BOTH {
        let mut rng = StdRng::from_rng(&mut streams);
        let cards = lists[side as usize];
        let opposing = lists[side.other() as usize];
        w.starting_deck(side, cards);
        let mut deck = composition(cat, cards)?;
        if let Some(&id) = opposing.iter().find(|&&id| cat[id].key == "TIME_875t") {
            deck.push(id);
        }
        for &id in cards {
            match cat[id].key.as_str() {
                "EDR_000" => w.cap = Mana(15),
                "JAIL_430" => {
                    ensure!(opposing.len() >= 20, "Copying requires 20 opposing cards");
                    deck.extend(opposing.choose_multiple(&mut rng, 20).copied());
                    w[side].hp = Health(40);
                    w[side].maximum = Health(40);
                }
                // Substitute a fixed sideboard choice as in the belief model.
                "JAIL_397" => w.gap(id, Fidelity::Estimated),
                // The returning unit, overflow and repeated imbue are absent.
                "TIME_020" | "JAIL_509" | "EDR_845" => w.gap(id, Fidelity::Omitted),
                _ => (),
            }
        }
        let policy = if side == Side::Us { keep } else { Keep::Curve };
        let n = if side == w.side { 3 } else { 4 };
        ensure!(deck.len() >= n, "Too few cards for the opening offer");
        deck.shuffle(&mut rng);
        if let Some(i) = deck.iter().position(|&id| cat[id].quest) {
            let last = deck.len() - 1;
            deck.swap(i, last);
        }
        let mut offer = deck.split_off(deck.len() - n);
        offer.reverse();
        let slots = keep_slots(cat, &offer, w[side.other()].class, policy);
        ensure!(
            deck.len() >= n - slots.len(),
            "Too few cards to replace this offer"
        );
        let mut rejected = Vec::new();
        for (i, mut id) in offer.into_iter().enumerate() {
            if !slots.contains(&i) {
                rejected.push(id);
                id = deck.pop().unwrap();
            }
            w.receive(side, Card::printed(cat, id));
        }
        // Return each physical copy only after all replacements. Inserting
        // uniformly preserves the relative order of shared future draws.
        for id in rejected {
            deck.insert(rng.random_range(0..=deck.len()), id);
        }
        if side != w.side {
            w.receive(side, Card::printed(cat, cat.coin));
        }
        w.players[side as usize].deck = deck.into_iter().map(|id| Card::printed(cat, id)).collect();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::Pools,
        state::Side::{Them, Us},
    };
    use serde_json::json;

    fn catalog() -> Catalog {
        let mut records: Vec<_> = (0..20)
            .map(|i| {
                json!({
                    "id":format!("SAMPLE_{i}"), "type":"SPELL","cost":9
                })
            })
            .collect();
        for id in [
            "JAIL_504",
            "TIME_875t",
            "TIME_020",
            "EDR_000",
            "JAIL_430",
            "JAIL_509",
            "CATA_130",
            "JAIL_202",
            "BE_208",
            "JAIL_EVENT_100",
            "CORE_EDR_004_2026",
            "JAIL_860",
            "JAIL_384",
            "X",
            "Q",
        ] {
            let tags: &[&str] = if id == "Q" { &["QUEST"] } else { &[] };
            records.push(json!({"id":id, "type":"MINION","cost":2, "health":1,
                "elite":matches!(id,"X"|"JAIL_384"),"mechanics":tags}));
        }
        Catalog::from_records(
            serde_json::from_value(records.into()).unwrap(),
            vec![],
            Default::default(),
            &[],
        )
        .unwrap()
    }

    fn inventory(w: &World<'_>, s: Side) -> Vec<CardId> {
        let p = &w.players[s as usize];
        let mut ids: Vec<_> = p
            .deck
            .iter()
            .map(|c| c.def)
            .chain(p.hand.iter().map(|h| h.card.def))
            .filter(|&id| id != w.cat.coin)
            .collect();
        ids.sort();
        ids
    }

    #[test]
    fn visible_offer_only() {
        let cat = catalog();
        let id = |name| cat.resolve(name).unwrap();
        let hand = [id("CATA_130"), id("JAIL_202"), id("CATA_130")];
        assert_eq!(keep_slots(&cat, &hand, Class::Mage, Keep::Curve), [0]);
        assert_eq!(keep_slots(&cat, &hand, Class::Hunter, Keep::Curve), [1]);
        let hand = [hand[0], hand[0], id("BE_208"), id("BE_208")];
        assert_eq!(
            keep_slots(&cat, &hand, Class::Hunter, Keep::Curve),
            [0, 2, 3]
        );
        let hand = [
            id("JAIL_EVENT_100"),
            id("CORE_EDR_004_2026"),
            id("SAMPLE_0"),
        ];
        assert_eq!(keep_slots(&cat, &hand, Class::Mage, Keep::Engine), [0, 1]);
        assert!(keep_slots(&cat, &hand, Class::Mage, Keep::Curve).is_empty());
    }

    #[test]
    fn paired_hands_and_replacement_order() -> Result<()> {
        let cat = catalog();
        let pools = Pools::new(&cat);
        let ids: Vec<_> = (0..20).map(CardId).collect();
        for first in BOTH {
            let run = |keep| {
                let mut w = World::new(&cat, &pools, [Class::Mage, Class::Hunter], 1);
                setup(&mut w, &ids, &ids, first, 19, keep).unwrap();
                w
            };
            let before = run(Keep::All);
            let after = run(Keep::Curve);
            let repeat = run(Keep::Curve);
            assert_eq!(after.side, first);
            assert_eq!(after.players[1].hand, before.players[1].hand);
            assert_eq!(after.players[1].deck, before.players[1].deck);
            assert!(after.players[0].hand.iter().all(|h| {
                h.card.def == cat.coin
                    || !before.players[0]
                        .hand
                        .iter()
                        .any(|original| original.card.def == h.card.def)
            }));
            let replaced = if first == Us { 3 } else { 4 };
            let untouched = &before.players[0].deck[..before.players[0].deck.len() - replaced];
            assert!(
                after.players[0]
                    .deck
                    .iter()
                    .filter(|c| untouched.contains(c))
                    .eq(untouched)
            );
            for s in BOTH {
                let p = &after.players[s as usize];
                assert_eq!(inventory(&after, s), ids);
                assert_eq!(p.hand, repeat.players[s as usize].hand);
                assert_eq!(p.deck, repeat.players[s as usize].deck);
                assert_eq!(p.hand.len(), if first == s { 3 } else { 5 });
                assert_eq!(p.hand.last().unwrap().card.def == cat.coin, first != s);
                assert_eq!(after[s].turn, 0);
            }
        }
        Ok(())
    }

    #[test]
    fn opening_events_and_seat_override() -> Result<()> {
        let cat = catalog();
        let pools = Pools::new(&cat);
        let mut w = World::new(&cat, &pools, [Class::Rogue, Class::Warrior], 1);
        let id = |key| cat.resolve(key).unwrap();
        let us = [
            "JAIL_504",
            "TIME_875t",
            "TIME_020",
            "Q",
            "EDR_000",
            "JAIL_860",
            "JAIL_509",
        ]
        .map(id);
        let them = ["JAIL_384", "X", "X", "Q"].map(id);
        setup(&mut w, &us, &them, Us, 23, Keep::Curve)?;
        assert_eq!(w.side, Them);
        assert_eq!(w.cap, Mana(15));
        assert!(w[Us].chef);
        for s in BOTH {
            assert_eq!(w.players[s as usize].hand[0].card.def, id("Q"));
        }
        assert_eq!(inventory(&w, Us).len(), 5);
        let other = inventory(&w, Them);
        assert!(other.contains(&id("TIME_875t")));
        assert_eq!(other.iter().filter(|&&k| k == id("X")).count(), 4);
        assert!(w.gaps.contains(&(id("TIME_020"), Fidelity::Omitted)));
        assert!(w.gaps.contains(&(id("JAIL_509"), Fidelity::Omitted)));
        Ok(())
    }

    #[test]
    fn copied_subset_preserves_both_original_decks() -> Result<()> {
        let cat = catalog();
        let pools = Pools::new(&cat);
        let mut w = World::new(&cat, &pools, [Class::Mage, Class::Priest], 1);
        let ids: Vec<_> = (0..20).map(CardId).collect();
        let mut theirs = vec![cat.resolve("Q")?; 19];
        theirs.push(cat.resolve("JAIL_430")?);
        setup(&mut w, &ids, &theirs, Us, 42, Keep::All)?;
        assert_eq!((w[Them].hp, w[Them].maximum), (Health(40), Health(40)));
        assert_eq!(inventory(&w, Us), ids);
        theirs.extend(ids);
        theirs.sort();
        assert_eq!(inventory(&w, Them), theirs);
        Ok(())
    }
}
