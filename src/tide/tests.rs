use super::{
    brain::{Glance, Mind},
    cards::*,
    score::{made, wears},
    *,
};
use crate::search::Game;
use rand::{Rng, SeedableRng, rngs::StdRng};

fn lib() -> &'static Library {
    Library::standard()
}
fn suit(c: u8) -> Suit {
    SUITS["CSDH".find(c as char).unwrap()]
}
/// "TH 9H" with an optional coat, as in "TH:glass".
fn cards(text: &str) -> Vec<Card> {
    let mut hand: Vec<_> = (text.split_whitespace().enumerate())
        .map(|(i, word)| {
            let (card, coat) = word.split_once(':').unwrap_or((word, "none"));
            let bytes = card.as_bytes();
            Card {
                id: 100 + i as u8,
                rank: 2 + "23456789TJQKA".find(bytes[0] as char).unwrap() as u8,
                suit: suit(bytes[1]),
                coat: serde_json::from_value(coat.into()).unwrap(),
            }
        })
        .collect();
    sorted(&mut hand);
    hand
}
fn at(id: &str) -> u8 {
    let find = |s: &Shell| s.id == id;
    lib()
        .shells
        .iter()
        .position(find)
        .unwrap_or_else(|| panic!("no shell {id}")) as u8
}
/// A run with these cards in hand and these shells from left to right.
fn table(hand: &str, shells: &str) -> Run {
    let mut run = Run::new(lib(), 1);
    run.hand.clear();
    for card in cards(hand) {
        run.hand.push(card);
    }
    for id in shells.split_whitespace() {
        let shell = at(id);
        let grown = lib().shells[usize::from(shell)].grown as f32;
        run.shelf.push(Mine { shell, grown });
    }
    run
}
fn mask(run: &Run, played: &str) -> u16 {
    cards(played).iter().fold(0, |mask, c| {
        let same = |h: &Card| h.rank == c.rank && h.suit == c.suit;
        mask | 1 << run.hand.iter().position(same).expect("the card is in hand")
    })
}
/// Points and mult of the played cards.
fn worth(hand: &str, played: &str, shells: &str) -> (f64, f64) {
    let run = table(hand, shells);
    let t = run.scene().tally(mask(&run, played), &mut ());
    (t.points, t.mult)
}

#[test]
fn poker_hands_are_recognized_with_the_cards_that_count() {
    let plain = Rules::default();
    let short = Rules {
        short: true,
        ..plain
    };
    let skips = Rules {
        skips: true,
        ..plain
    };
    let blend = Rules {
        blend: true,
        ..plain
    };
    let every = Rules {
        every: true,
        ..plain
    };
    for (text, rules, kind, scoring) in [
        ("KH 9C 4D 3S 2H", plain, Kind::High, 1),
        ("KH KC 4D 3S 2H", plain, Kind::Pair, 2),
        ("KH KC 4D 4S 2H", plain, Kind::TwoPair, 4),
        ("KH KC KD 4S 2H", plain, Kind::Three, 3),
        ("TH 9C 8D 7S 6H", plain, Kind::Straight, 5),
        ("AH KC QD JS TH", plain, Kind::Straight, 5),
        ("AH 5C 4D 3S 2H", plain, Kind::Straight, 5),
        ("AH KC QD 3S 2H", plain, Kind::High, 1),
        ("AH 9H 7H 3H 2H", plain, Kind::Flush, 5),
        ("KH KC KD 4S 4H", plain, Kind::FullHouse, 5),
        ("KH KC KD KS 4H", plain, Kind::Four, 4),
        ("TH 9H 8H 7H 6H", plain, Kind::StraightFlush, 5),
        ("KH KC KD KS KH", plain, Kind::Five, 5),
        ("TH 9C 8D 7S 2H", plain, Kind::High, 1),
        ("TH 9C 8D 7S 2H", short, Kind::Straight, 4),
        ("TH 9H 8H 2H 2C", short, Kind::Flush, 4),
        ("TH 8C 7D 5S 3H", skips, Kind::Straight, 5),
        ("TH 7C 6D 5S 4H", skips, Kind::High, 1),
        ("AH 9D 7H 3D 2H", blend, Kind::Flush, 5),
        ("AH 9D 7H 3D 2C", blend, Kind::High, 1),
        ("AH 9H 7C:foamy 3H 2H", plain, Kind::Flush, 5),
        ("KH KC 4D 3S 2H", every, Kind::Pair, 5),
    ] {
        let hand = cards(text);
        let m = made(&hand, (1 << hand.len()) - 1, rules);
        assert_eq!((m.kind, m.scoring.count_ones()), (kind, scoring), "{text}");
    }
    let full = made(&cards("KH KC KD 4S 4H"), 0b11111, plain).contains;
    for kind in [Kind::Pair, Kind::TwoPair, Kind::Three] {
        assert!(
            full & 1 << kind as u16 != 0,
            "a full house contains {kind:?}"
        );
    }
    assert!(wears(cards("7C:foamy")[0], Suit::Hearts, plain));
}

#[test]
fn shells_act_from_left_to_right_and_change_each_other() {
    let (hand, pair) = ("KH KC 9D 7S 3H", "KH KC");
    let worth = |shells: &str| worth(hand, pair, shells);
    let base = worth("");
    assert_eq!(base, (30., 2.));
    assert_eq!(worth("limpet"), (30., 7.));
    // Adding before multiplying beats the other way round.
    assert_eq!(worth("limpet cone"), (30., 14.));
    assert_eq!(worth("cone limpet"), (30., 9.));
    // A copy, a copy of a copy, and a copy of nothing.
    assert_eq!(worth("hermit limpet"), (30., 12.));
    assert_eq!(worth("hermit hermit limpet"), (30., 17.));
    assert_eq!(worth("limpet hermit"), (30., 7.));
    assert_eq!(worth("limpet argonaut"), (30., 12.));
    assert_eq!(worth("argonaut limpet"), (30., 7.));
    // Twice, also for a copy.
    assert_eq!(worth("barnacle limpet"), (30., 12.));
    assert_eq!(worth("barnacle hermit limpet"), (30., 17.));
    // A reaction to each time another shell adds mult.
    assert_eq!(worth("spindle barnacle limpet"), (70., 12.));
    // Cards on their own do not set it off.
    assert_eq!(worth("spindle"), base);
    // Counting repeats: each king once more, and hearts for three mult each.
    assert_eq!(worth("triton cockle"), (50., 8.));
    assert_eq!(worth("chiton limpet"), (30., 13.));
}

#[test]
fn coats_change_what_a_card_is_worth() {
    let worth = |hand| worth(hand, "KH", "").0 * worth(hand, "KH", "").1;
    assert_eq!(worth("KH 9C"), 15.);
    assert_eq!(worth("KH:sandy 9C"), 55.);
    assert_eq!(worth("KH:coral 9C"), 90.);
    assert_eq!(worth("KH:glass 9C"), 30.);
    assert_eq!(worth("KH:echo 9C"), 25.);
    assert_eq!(worth("KH 9C:anchor"), 22.5);
}

#[test]
fn growth_copies_and_eating_work_across_hands() {
    let mut run = table("KH KC 9D 7S 3H", "nautilus hermit");
    run.lib = lib();
    run.apply(Action::Play(1), &mut ());
    run.apply(Action::Play(1), &mut ());
    assert_eq!(run.shelf[0].grown, 2.);
    // A hermit in front of it uses its growth, but does not grow it twice.
    let mut run = table("KH KC 9D 7S 3H", "hermit nautilus");
    run.shelf[1].grown = 4.;
    let t = run.scene().tally(1, &mut ());
    assert_eq!((t.mult, t.grown), (11., [0., 1., 0., 0., 0.]));
    // The snail eats its right neighbor when the next tide comes in.
    let mut run = table("KH", "limpet moon_snail cockle auger");
    run.phase = Phase::Stall;
    run.tide = 1;
    let mut log = vec![];
    run.apply(Action::Leave, &mut log);
    assert!(log.contains(&Event::Ate { shell: 1, meal: 2 }));
    let ids: Vec<_> = (0..run.shelf.len())
        .map(|i| run.shell(i).id.as_str())
        .collect();
    assert_eq!(ids, ["limpet", "moon_snail", "auger"]);
    assert_eq!(run.shelf[1].grown, 1.5);
}

/// Put a guest at the table.
fn visit(mut run: Run, id: &str) -> Run {
    run.guest = lib().guests.iter().position(|g| g.id == id).unwrap() as u8;
    run.tide = 2;
    run
}

#[test]
fn guests_bend_the_rules_of_their_tide() {
    let hand = "KH KC 9D 7S 3H 2H";
    let calm = table(hand, "limpet");
    let score = |run: &Run, cards: u16| {
        let mut run = *run;
        run.apply(Action::Play(cards), &mut ());
        run.score
    };
    assert_eq!(score(&calm, 0b11), 210.);
    let mut squid = visit(calm, "squid");
    squid.ink = Suit::Hearts;
    assert_eq!(
        score(&squid, 0b11),
        140.,
        "the red king helps to pair but is worth nothing"
    );
    assert_eq!(score(&visit(calm, "jellyfish"), 0b11), 70.);
    assert_eq!(score(&visit(calm, "stingray"), 0b11), 25. * 6.);
    let whale = visit(calm, "whale");
    assert_eq!(whale.target(), 1.5 * visit(calm, "squid").target());
    let walrus = visit(calm, "walrus");
    assert!(!walrus.legal(Action::Play(0b11)) && walrus.legal(Action::Play(0b11111)));
    let mut pinched = visit(calm, "lobster");
    pinched.pinched = Some(0);
    assert_eq!(score(&pinched, 0b11), 60.);
    let mut parrot = visit(calm, "parrotfish");
    parrot.apply(Action::Play(1), &mut ());
    let before = parrot.score;
    let high = (1..1 << parrot.hand.len())
        .find(|&m: &u16| m.count_ones() == 1)
        .unwrap();
    parrot.apply(Action::Play(high), &mut ());
    assert_eq!(parrot.score, before, "a second high card is old news");
    let mut gull = visit(calm, "gull");
    let mut log = vec![];
    gull.apply(Action::Play(1), &mut log);
    assert!(
        log.iter()
            .any(|e| matches!(e, Event::Stolen { cards } if cards.len() == 2))
    );
    let mut shark = visit(calm, "shark");
    shark.pearls = 3;
    shark.apply(Action::Play(0b11111), &mut ());
    assert_eq!(shark.pearls, 0);
}

#[test]
fn beating_a_tide_pays_and_opens_the_stall() {
    let mut run = table("KH KC 9D:gilded 7S 3H", "sand_dollar");
    run.score = run.target() - 1.;
    run.pearls = 12;
    let mut log = vec![];
    run.apply(Action::Play(1), &mut log);
    let pay = Event::Pay {
        reward: 3,
        hands: 3,
        interest: 2,
        gilded: 3,
    };
    assert!(log.contains(&pay), "{log:?}");
    assert_eq!(
        (run.pearls, run.phase, run.tide),
        (12 + 11 + 4, Phase::Stall, 1)
    );
    assert_eq!(run.offers.len(), 5);
    // Losing ends the run.
    let mut run = table("KH KC 9D 7S 3H", "");
    run.hands = 1;
    run.apply(Action::Play(1), &mut ());
    assert_eq!(run.phase, Phase::Lost);
}

#[test]
fn shells_that_multiply_are_shelved_last() {
    let mut run = table("KH", "");
    for id in ["cone", "limpet", "tulip", "cockle"] {
        run.shelve(at(id));
    }
    let ids: Vec<_> = (0..4).map(|i| run.shell(i).id.as_str()).collect();
    assert_eq!(ids, ["limpet", "cockle", "cone", "tulip"]);
}

/// Play at random, but only moves the rules allow.
fn stumble(seed: u64, mut watch: impl FnMut(&Run, Action, &[Event])) -> Run {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut run = Run::new(lib(), seed);
    // Rich and safe enough to see everything.
    run.pearls = 60;
    let mut log = vec![];
    while matches!(run.phase, Phase::Tide | Phase::Stall) {
        let n = run.hand.len();
        let mut any = || loop {
            let cards = rng.random::<u16>() & ((1u32 << n) - 1) as u16;
            if (1..=5).contains(&cards.count_ones()) {
                break cards;
            }
        };
        let (cards, few) = (any(), 1 << (any().trailing_zeros()));
        let picks = [
            Action::Play(cards),
            Action::Discard(cards),
            Action::Pour {
                bottle: 0,
                cards: 0,
            },
            Action::Pour {
                bottle: 0,
                cards: few,
            },
            Action::Buy(rng.random_range(0..5)),
            Action::Sell(rng.random_range(0..5)),
            Action::Shift {
                from: rng.random_range(0..5),
                to: rng.random_range(0..5),
            },
            Action::Reroll,
            Action::Leave,
        ];
        let action = if rng.random_range(0..3) == 0 {
            // Random cards rarely make a flush.
            let mut ideas = vec![];
            Mind::new(run).actions(&mut ideas);
            ideas[rng.random_range(0..ideas.len())]
        } else {
            picks[rng.random_range(0..picks.len())]
        };
        if !run.legal(action) {
            continue;
        }
        log.clear();
        let before = run;
        run.apply(action, &mut log);
        // Help it along, so that late tides are seen as well.
        if run.phase == Phase::Tide && rng.random_range(0..3) == 0 {
            run.score = run.target() - 1.;
        }
        watch(&before, action, &log);
        run.pearls = run.pearls.max(10);
    }
    run
}

#[test]
fn any_legal_play_keeps_the_run_in_order() {
    let mut guests = 0u32;
    let mut won = 0;
    let mut acted = std::collections::BTreeSet::new();
    for seed in 0..150 {
        let end = stumble(seed, |run, action, log| {
            let mut ids: Vec<_> = run.owned().map(|c| c.id).collect();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(
                ids.len(),
                run.owned().count(),
                "every card has its own number"
            );
            assert!(run.owned().all(|c| (2..=14).contains(&c.rank)));
            assert!(run.hand.is_sorted_by_key(|c| std::cmp::Reverse(c.rank)));
            assert!(run.score.is_finite() && run.pearls >= 0);
            if let Action::Play(cards) = action {
                // The preview is what happens.
                let tally = run.scene().tally(cards, &mut ());
                let score = log.iter().find_map(|e| match e {
                    Event::Score { total, .. } => Some(*total),
                    _ => None,
                });
                let stale = log.contains(&Event::Stale);
                assert_eq!(score, Some(if stale { 0. } else { tally.total() }));
            }
            for event in log {
                let shell = match event {
                    Event::Gain { shell: Some(i), .. } | Event::Ate { shell: i, .. } => *i,
                    Event::Broke { shell } => *shell,
                    _ => continue,
                };
                acted.insert(run.shell(shell.into()).id.clone());
            }
            guests |= run.seen;
        });
        won += u32::from(end.phase == Phase::Won);
        assert!(end.tide <= lib().tides());
    }
    assert!(won > 5, "random play with help gets to the end: {won}");
    assert_eq!(guests.count_ones() as usize, lib().guests.len());
    let quiet = |s: &&Shell| {
        !acted.contains(&s.id) && s.effects.iter().any(|e| !matches!(e.act, Act::Again(_)))
    };
    let quiet: Vec<_> = lib().shells.iter().filter(quiet).map(|s| &s.id).collect();
    assert!(quiet.is_empty(), "never did anything: {quiet:?}");
}

#[test]
fn one_seed_brings_everyone_the_same_luck() {
    let (mut a, mut b) = (Run::new(lib(), 9), Run::new(lib(), 9));
    assert_eq!(a.hand, b.hand);
    // Different play, then the same next tide.
    a.apply(Action::Discard(0b11), &mut ());
    a.score = a.target();
    b.score = b.target();
    a.apply(Action::Play(1), &mut ());
    b.apply(Action::Play(0b110), &mut ());
    assert_eq!((a.phase, b.phase), (Phase::Stall, Phase::Stall));
    assert_eq!(a.offers, b.offers);
    a.apply(Action::Leave, &mut ());
    b.apply(Action::Leave, &mut ());
    assert_eq!((a.hand, a.guest), (b.hand, b.guest));
}

#[test]
fn the_computer_cannot_see_the_deck() {
    let mut rng = StdRng::seed_from_u64(5);
    for seed in 0..60 {
        let mut mind = Mind::new(Run::new(lib(), seed));
        let mut odds = vec![];
        for _ in 0..80 {
            if mind.actor().is_none() {
                break;
            }
            let (mut actions, mut others) = (vec![], vec![]);
            mind.actions(&mut actions);
            let mut other = mind.clone();
            other.redeal(0, &mut rng);
            other.actions(&mut others);
            assert_eq!(actions, others);
            for m in [&mind, &other] {
                m.instinct(&actions, &mut odds);
            }
            let (left, right) = odds.split_at(actions.len());
            assert_eq!(left, right);
            assert_eq!(mind.run.outlook(), other.run.outlook());
            assert!(actions.iter().all(|&a| mind.run.legal(a)));
            odds.clear();
            let pick = rng.random_range(0..actions.len());
            mind.apply(actions[pick]);
        }
    }
}

#[test]
fn a_glance_never_misses_a_hand() {
    let mut rng = StdRng::seed_from_u64(3);
    let mut found = [0; KINDS];
    for round in 0..4000 {
        let rules = Rules {
            short: round & 1 != 0,
            skips: round & 2 != 0,
            blend: round & 4 != 0,
            ..Rules::default()
        };
        let mut hand: Vec<_> = (0..8)
            .map(|id| Card {
                id,
                rank: rng.random_range(5..=14),
                suit: SUITS[rng.random_range(0..4)],
                coat: if rng.random_range(0..8) == 0 {
                    Coat::Foamy
                } else {
                    Coat::None
                },
            })
            .collect();
        sorted(&mut hand);
        let look = Glance::new(&hand, rules);
        for cards in (1..256u16).filter(|c| c.count_ones() <= PLAY) {
            let made = made(&hand, cards, rules);
            if made.scoring == cards {
                found[made.kind as usize] += 1;
                assert!(
                    look.promising(cards),
                    "{hand:?} {cards:b} {made:?} {rules:?}"
                );
            }
        }
    }
    assert!(found.iter().all(|&n| n > 10), "{found:?}");
}

#[test]
fn every_text_is_complete() {
    for s in &lib().shells {
        let text = text::shell(s, s.grown);
        assert!(text.ends_with('.') && text.len() > 5, "{}: {text}", s.id);
        println!("{}: {text}", s.name);
    }
    for b in &lib().bottles {
        println!("{}: {}", b.name, text::bottle(b));
    }
    for g in &lib().guests {
        let text = text::guest(g, Some(Suit::Clubs));
        assert!(text.ends_with('.'), "{}", g.id);
        println!("{}: {text}", g.name);
    }
}
