use super::{brain::instinct, *};
use rand::{SeedableRng, rngs::StdRng, seq::IndexedRandom};

fn lib() -> &'static Library {
    Library::standard()
}
fn card(id: &str) -> Item {
    let (id, sharp) = id.strip_suffix('+').map_or((id, false), |id| (id, true));
    let def = lib().cards.iter().position(|c| c.id == id);
    Item {
        def: def.unwrap_or_else(|| panic!("no card {id}")) as u8,
        sharp,
    }
}
fn find(id: &str) -> u8 {
    lib().finds.iter().position(|f| f.id == id).expect("a find") as u8
}

/// A fight in your turn against these creatures, with this hand. Every creature
/// has 100 health and plans its first move.
struct Scene(Dive);
impl Scene {
    fn new(foes: &[&str], hand: &[&str]) -> Self {
        Self::with(foes, hand, &[])
    }
    fn with(foes: &[&str], hand: &[&str], finds: &[&str]) -> Self {
        let mut run = Dive::new(lib(), 5);
        for f in finds {
            run.own(find(f), &mut ());
        }
        run.phase = Phase::Turn;
        run.fight.turn = 1;
        run.fight.air = 3;
        for f in foes {
            let def = lib().foes.iter().position(|x| x.id == *f).expect("a foe") as u8;
            let mut dice = Dice(1);
            run.join(def, &mut dice);
        }
        for f in run.fight.foes.iter_mut() {
            f.body = Body::new(100);
            f.plan = 0;
        }
        let mut scene = Self(run);
        for c in hand {
            scene.hold(c);
        }
        scene
    }
    fn hold(&mut self, c: &str) {
        let held = self.held(c);
        self.0.fight.hand.push(held);
    }
    fn held(&mut self, c: &str) -> Held {
        let Item { def, sharp } = card(c);
        Held {
            id: self.0.id(),
            def,
            sharp,
            ..Held::default()
        }
    }
    fn draws(mut self, cards: &[&str]) -> Self {
        for c in cards.iter().rev() {
            let held = self.held(c);
            self.0.fight.draw.push(held);
        }
        self
    }
    /// Play a card from the hand, at the first creature if it needs one.
    fn play(&mut self, c: &str) -> Vec<Event> {
        self.play_at(c, 0)
    }
    fn play_at(&mut self, c: &str, at: u8) -> Vec<Event> {
        let Item { def, sharp } = card(c);
        let hand = &self.0.fight.hand;
        let i = hand.iter().position(|h| h.def == def && h.sharp == sharp);
        let i = i.unwrap_or_else(|| panic!("no {c} in hand")) as u8;
        let aimed = lib().card(def).faces[usize::from(sharp)].aimed();
        self.act(Action::Play {
            card: i,
            at: if aimed { at } else { NONE },
        })
    }
    fn act(&mut self, action: Action) -> Vec<Event> {
        assert!(self.0.legal(action), "{action:?} in {:?}", self.0.phase);
        let mut log = vec![];
        self.0.apply(action, &mut log);
        log
    }
    /// End the turn and let the creatures go on with their first moves.
    fn end(&mut self) -> Vec<Event> {
        let mut log = self.act(Action::End);
        while let Phase::Plan(_) = self.0.phase {
            let mut open = vec![];
            self.0.actions(&mut open);
            log.extend(self.act(open[0]));
        }
        log
    }
    fn hurt(&self, i: usize) -> i16 {
        100 - self.0.fight.foes[i].body.health
    }
    fn you(&mut self) -> &mut Body {
        &mut self.0.you
    }
    fn foe(&mut self, i: usize) -> &mut Body {
        &mut self.0.fight.foes[i].body
    }
    fn names(&self) -> Vec<&'static str> {
        let hand = self.0.fight.hand.iter();
        hand.map(|h| lib().card(h.def).id.as_str()).collect()
    }
}

#[test]
fn hits_and_guard_add_up() {
    let mut s = Scene::new(&["polyp"], &["jab", "brace", "jab+"]);
    s.play("jab");
    s.play("brace");
    assert_eq!((s.hurt(0), s.0.you.guard, s.0.fight.air), (6, 5, 1));
    // The polyp slaps for 7: guard catches 5.
    s.end();
    assert_eq!((s.0.you.health, s.0.you.guard), (70, 0));
    assert_eq!(s.0.fight.turn, 2);
}

#[test]
fn might_weary_and_exposed_bend_a_hit() {
    let mut s = Scene::new(&["polyp"], &[]);
    let hit = |s: &mut Scene| {
        let before = s.hurt(0);
        s.hold("jab");
        s.0.fight.air = 3;
        s.play("jab");
        s.hurt(0) - before
    };
    s.you().set(Status::Might, 2);
    assert_eq!(hit(&mut s), 8);
    s.foe(0).set(Status::Exposed, 1);
    assert_eq!(hit(&mut s), 12);
    // Rounded down once, at the end: 8 * 3/4 * 3/2.
    s.you().set(Status::Weary, 1);
    assert_eq!(hit(&mut s), 9);
    s.you().set(Status::Might, -20);
    assert_eq!(hit(&mut s), 0);
}

#[test]
fn wearing_off_waits_for_the_turn_of_whoever_suffers() {
    // The figurehead's stare leaves you exposed for two of your enemies' turns.
    let mut s = Scene::new(&["figurehead"], &[]);
    s.0.fight.foes[0].plan = 2;
    s.end();
    assert_eq!(s.0.you.has(Status::Exposed), 2);
    s.0.fight.foes[0].plan = 0;
    s.end();
    assert_eq!(s.0.you.has(Status::Exposed), 1);
    // What you put on a creature counts for its next turn and then one less.
    s.foe(0).set(Status::Weary, 2);
    s.end();
    assert_eq!(s.foe(0).has(Status::Weary), 1);
}

#[test]
fn venom_ignores_guard_and_fades() {
    let mut s = Scene::new(&["polyp"], &["sting_vial"]);
    s.foe(0).guard = 50;
    s.foe(0).set(Status::Anchored, 1);
    s.play("sting_vial");
    s.end();
    assert_eq!(s.hurt(0), 6);
    assert_eq!(s.foe(0).has(Status::Venom), 5);
}

#[test]
fn slips_spines_and_crust() {
    let mut s = Scene::new(&["polyp"], &["one_two", "jab", "jab"]);
    s.foe(0).set(Status::Slips, 1);
    s.foe(0).set(Status::Spines, 3);
    s.play("one_two");
    // The first of two hits slips off, and only the second meets the spines.
    assert_eq!((s.hurt(0), s.0.you.health), (4, 69));
    s.foe(0).set(Status::Spines, 0);
    s.foe(0).set(Status::Crust, 4);
    s.play("jab");
    assert_eq!(s.foe(0).has(Status::Crust), 3);
    s.end();
    assert_eq!(s.foe(0).guard, 3);
}

#[test]
fn echo_plays_an_attack_twice() {
    let mut s = Scene::new(&["polyp"], &["wind_up+", "brace", "jab", "jab"]);
    s.play("wind_up+");
    s.play("brace");
    assert_eq!(s.0.you.guard, 5);
    s.play("jab");
    assert_eq!(s.hurt(0), 12);
    s.play("jab");
    assert_eq!(s.hurt(0), 18);
}

#[test]
fn sinking_drifting_and_staying() {
    let hand = ["ink", "diving_bell", "clear_head", "jab"];
    let mut s = Scene::new(&["polyp"], &hand).draws(&["jab", "jab", "jab", "brace"]);
    s.play("clear_head");
    assert_eq!(s.0.fight.sunk.len(), 1);
    s.end();
    // The hatch stayed, the ink sank by itself, the rest went and came again.
    assert_eq!(s.0.fight.sunk.len(), 2);
    assert!(s.names().contains(&"diving_bell"));
    assert_eq!(s.names().len(), 6);
}

#[test]
fn picks_ask_only_when_there_is_a_choice() {
    let mut s = Scene::new(&["polyp"], &["overboard", "jab", "brace"]);
    s.play("overboard");
    assert_eq!(s.0.phase, Phase::Pick(Pick::Sink, 1));
    s.act(Action::Pick(1));
    assert_eq!((s.names(), s.0.phase), (vec!["jab"], Phase::Turn));
    s.hold("overboard");
    s.play("overboard");
    assert_eq!((s.names().len(), s.0.phase), (0, Phase::Turn));
    assert_eq!(s.0.fight.sunk.len(), 2);
}

#[test]
fn sharpening_lasts_for_the_fight_only() {
    let mut s = Scene::new(&["polyp"], &["whetstone", "jab", "jab+"]);
    // Only one card can get any better, so nobody has to ask.
    s.play("whetstone");
    s.play("jab+");
    assert_eq!(s.hurt(0), 9);
    assert!(s.0.deck.iter().all(|c| !c.sharp));
}

#[test]
fn powers_wait_for_their_moment() {
    let mut s = Scene::new(
        &["polyp", "polyp"],
        &["undertow", "fish_knife", "fish_knife"],
    );
    s.play("undertow");
    s.play("fish_knife");
    s.play("fish_knife");
    assert_eq!((s.hurt(0), s.hurt(1)), (8, 0));
    s.hold("fish_knife");
    s.play("fish_knife");
    assert_eq!((s.hurt(0), s.hurt(1)), (20, 8));
    assert!(
        s.0.fight
            .discard
            .iter()
            .all(|h| h.def != card("undertow").def)
    );
}

#[test]
fn numbers_count_what_they_say() {
    let mut s = Scene::new(&["polyp"], &["ram+", "whirlpool", "all_out", "jab", "jab"]);
    s.you().guard = 11;
    s.play("ram+");
    assert_eq!(s.hurt(0), 11);
    s.play("all_out");
    assert_eq!(s.hurt(0), 11 + 24);
    assert_eq!((s.names().len(), s.0.fight.sunk.len()), (0, 4));
    s.hold("whirlpool");
    s.0.fight.air = 3;
    s.play("whirlpool");
    assert_eq!((s.hurt(0), s.0.fight.air), (35 + 18, 0));
}

#[test]
fn killing_pays_and_ends_the_fight() {
    let mut s = Scene::new(&["polyp", "polyp"], &["empty_pockets", "jab"]);
    s.foe(0).health = 9;
    s.foe(1).health = 5;
    let pearls = s.0.pearls;
    s.play("empty_pockets");
    assert_eq!(s.0.pearls, pearls + 12);
    let log = s.play("jab");
    assert!(log.contains(&Event::Won { rank: Rank::Easy }));
    assert_eq!(s.0.phase, Phase::Loot);
    assert_eq!(s.0.loot.len(), 3);
    let deck = s.0.deck.len();
    s.act(Action::Take(1));
    assert_eq!((s.0.deck.len(), s.0.phase), (deck + 1, Phase::Map));
}

#[test]
fn finds_do_what_they_promise() {
    let mut s = Scene::with(
        &["polyp"],
        &["jab"],
        &["sponge", "cork", "lifebuoy", "pet_oyster"],
    );
    assert_eq!((s.0.you.health, s.0.you.limit), (81, 81));
    s.end();
    assert_eq!(s.0.you.health, 80);
    s.you().health = 3;
    s.you().set(Status::Venom, 9);
    s.0.fester(0, &mut ());
    assert_eq!((s.0.you.health, s.0.rescued), (32, true));
    s.foe(0).health = 1;
    s.0.fight.hand.clear();
    s.hold("jab");
    s.play("jab");
    assert_eq!(s.0.you.limit, 83);
}

#[test]
fn a_creature_waits_before_it_repeats_itself() {
    let mut s = Scene::new(&["moray"], &[]);
    assert_eq!(s.0.plans(&s.0.fight.foes[0]).count(), 3);
    s.act(Action::End);
    // It has just lunged.
    let open: Vec<_> = s.0.plans(&s.0.fight.foes[0]).collect();
    assert_eq!(open, [1, 2]);
    s.act(Action::Plan(2));
    s.act(Action::End);
    assert_eq!(s.0.plans(&s.0.fight.foes[0]).count(), 3);
}

#[test]
fn a_guardian_loses_its_temper_once() {
    let mut s = Scene::new(&["lobster"], &[]);
    let rage = |s: &Scene| s.0.plans(&s.0.fight.foes[0]).any(|m| m == 4);
    assert!(!rage(&s));
    s.foe(0).health = 49;
    assert!(rage(&s));
    s.0.fight.foes[0].plan = 4;
    s.act(Action::End);
    assert!(!rage(&s));
}

#[test]
fn what_you_see_coming_is_what_comes() {
    let mut s = Scene::new(&["swordfish", "polyp"], &["net"]);
    s.0.fight.foes[0].plan = 1;
    s.foe(0).set(Status::Might, 2);
    s.you().set(Status::Exposed, 1);
    s.play_at("net", 0);
    let seen = s.0.threat();
    let guard = s.0.you.guard;
    let before = s.0.you.health;
    s.end();
    assert_eq!(before - s.0.you.health, seen - guard);
}

#[test]
fn the_pressure_ends_every_fight() {
    let mut s = Scene::new(&["polyp"], &[]);
    s.0.fight.turn = fight::CALM;
    s.you().health = 40;
    s.you().guard = 500;
    s.you().set(Status::Anchored, 1);
    assert!(s.end().contains(&Event::Pressure));
    assert_eq!(s.0.you.health, 38);
    s.end();
    assert_eq!(s.0.you.health, 34);
    while !s.0.over() {
        s.end();
    }
    assert_eq!(s.0.phase, Phase::Lost);
}

#[test]
fn a_map_leads_everywhere_it_shows() {
    for seed in 0..300 {
        let mut run = Dive::new(lib(), seed);
        for depth in 0..DEPTHS {
            run.depth = depth;
            run.row = 0;
            run.chart();
            let rooms = |row: usize| (0..COLS).filter(move |&c| run.map[row][c] != Site::None);
            assert!(rooms(0).count() >= 3);
            for row in 0..ROWS - 1 {
                for col in rooms(row) {
                    let ways = run.ways[row][col];
                    let next = (0..COLS).filter(|&c| ways & 1 << c != 0);
                    assert!(ways != 0 && next.clone().all(|c| run.map[row + 1][c] != Site::None));
                    // Two ways never cross.
                    if row < ROWS - 2 && col + 1 < COLS && ways & 1 << (col + 1) != 0 {
                        assert_eq!(run.ways[row][col + 1] & 1 << col, 0);
                    }
                }
                for col in rooms(row + 1) {
                    assert!(rooms(row).any(|c| run.ways[row][c] & 1 << col != 0));
                }
            }
            let has = |site| run.map.iter().flatten().any(|&s| s == site);
            assert!(
                has(Site::Trader) && has(Site::Brute) && run.map[ROWS - 1][0] == Site::Guardian
            );
        }
    }
}

#[test]
fn every_run_ends_and_stays_sound() {
    for seed in 0..400 {
        let mut run = Dive::new(lib(), seed);
        let mut rng = StdRng::seed_from_u64(seed);
        let (mut actions, mut odds, mut n) = (vec![], vec![], 0);
        while !run.over() {
            run.actions(&mut actions);
            assert!(!actions.is_empty(), "stuck in {:?}", run.phase);
            let mut action = *actions.choose(&mut rng).expect("not empty");
            // Half of the runs get somewhere, the other half does silly things.
            if seed % 2 == 0 && rng.random_bool(0.9) {
                action = instinct(&run, &mut vec![], &mut odds, 3., &mut rng);
                assert!(actions.contains(&action), "{action:?} in {:?}", run.phase);
            }
            actions.clear();
            run.apply(action, &mut ());
            let you = run.you;
            assert!(you.health <= you.limit && you.guard >= 0 && run.pearls >= 0);
            assert!(run.over() || you.health > 0);
            if run.fighting() {
                let f = &run.fight;
                assert!(!f.foes.is_empty() && f.foes.iter().all(|f| f.body.health > 0));
                let held = f.hand.iter().chain(f.draw.iter()).chain(f.discard.iter());
                let mut ids: Vec<_> = held.map(|h| h.id).collect();
                let all = ids.len();
                ids.sort_unstable();
                ids.dedup();
                assert_eq!(ids.len(), all, "two cards with one id");
            }
            n += 1;
            assert!(n < 20_000, "seed {seed} never ends");
        }
        assert!((run.phase == Phase::Won) <= (run.rooms == DEPTHS * ROWS as u8));
    }
}

#[test]
fn the_same_seed_is_the_same_dive() {
    let play = || {
        let mut run = Dive::new(lib(), 1967);
        let mut rng = StdRng::seed_from_u64(1);
        let mut log = vec![];
        while !run.over() {
            let action = instinct(&run, &mut vec![], &mut vec![], 3., &mut rng);
            run.apply(action, &mut log);
        }
        log
    };
    assert_eq!(play(), play());
}

#[test]
fn guessing_keeps_everything_in_sight() {
    let mut s = Scene::new(&["polyp"], &["jab"]).draws(&["jab", "brace", "duck", "net", "ram"]);
    let before = s.0;
    s.0.reseed(9);
    let sorted = |run: &Dive| {
        let mut all: Vec<_> = run.fight.draw.iter().map(|h| h.id).collect();
        all.sort_unstable();
        all
    };
    assert_eq!(sorted(&before), sorted(&s.0));
    assert_eq!(before.fight.hand.iter().count(), 1);
    assert_eq!(before.map, s.0.map);
    assert_eq!(before.you, s.0.you);
}

#[test]
fn every_deal_has_a_way_out() {
    for deal in &lib().deals {
        let poor =
            |t: &Term| matches!(t, Term::Pearls(n) | Term::Health(n) | Term::Limit(n) if *n < 0);
        let free = deal.offers.iter().any(|o| !o.terms.iter().any(poor));
        assert!(free, "{} can leave you stuck", deal.id);
    }
}

#[test]
fn thinking_beats_guessing() {
    let progress = |thinks: bool| -> u32 {
        (0..60)
            .map(|seed| {
                let mut run = Dive::new(lib(), seed);
                let mut rng = StdRng::seed_from_u64(seed);
                while !run.over() {
                    let mut actions = vec![];
                    run.actions(&mut actions);
                    let action = if thinks || matches!(run.phase, Phase::Plan(_)) {
                        instinct(&run, &mut vec![], &mut vec![], 3., &mut rng)
                    } else {
                        *actions.choose(&mut rng).expect("a move")
                    };
                    run.apply(action, &mut ());
                }
                u32::from(run.rooms)
            })
            .sum()
    };
    let (good, bad) = (progress(true), progress(false));
    assert!(good > bad * 2, "{good} rooms against {bad}");
}

#[test]
fn texts_say_what_the_rules_do() {
    let say = |id: &str| {
        let item = card(id);
        let c = lib().card(item.def);
        text::face(
            lib(),
            &c.faces[usize::from(item.sharp)],
            c.kind == Kind::Junk,
            None,
        )
    };
    for (id, says) in [
        ("volley", "Deal 2 damage 4 times."),
        ("ram", "Deal damage equal to your guard."),
        (
            "haymaker+",
            "Deal 14 damage, plus 5 for each attack you played before it this turn.",
        ),
        (
            "whirlpool",
            "Deal 6 damage to every enemy for each air you spend.",
        ),
        (
            "lead_boot",
            "Deal 8 damage. If it has Exposed: Draw 1 card.",
        ),
        (
            "undertow",
            "Every 3rd attack: Deal 8 damage to every enemy.",
        ),
        (
            "panic_swing",
            "Deal 13 damage. Put 1 Silt into your discard pile.",
        ),
        (
            "deep_pact",
            "Starts in your hand. Lose 5 health. Gain 2 air. Draw 3 cards. Sinks.",
        ),
        (
            "earworm",
            "In your hand at the end of your turn: Lose 2 health.",
        ),
    ] {
        assert_eq!(say(id), says);
    }
    // In your hand the numbers follow what is on you.
    let mut s = Scene::new(&["polyp"], &["brass_shoulder"]);
    s.you().set(Status::Might, 3);
    s.you().set(Status::Leaky, 1);
    let lens = text::Lens {
        run: &s.0,
        foe: None,
        grown: 0,
    };
    let now = text::face(
        lib(),
        &lib().card(card("brass_shoulder").def).faces[0],
        false,
        Some(&lens),
    );
    assert_eq!(now, "Gain 3 guard. Deal 8 damage.");
    for f in &lib().finds {
        assert!(!text::find(lib(), f).is_empty(), "{}", f.id);
    }
}
