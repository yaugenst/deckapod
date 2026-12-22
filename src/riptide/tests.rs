use super::{
    cards::{Act, When},
    *,
};
use rand::{Rng, SeedableRng, rngs::StdRng};

fn lib() -> &'static Library {
    Library::standard()
}
fn id(name: &str) -> CardId {
    lib().find(name).unwrap_or_else(|| panic!("no {name}"))
}

/// The first main phase of player 0 on an otherwise empty table. Both have
/// plenty of every basic land and a deck of lands.
fn stage() -> Riptide {
    let deck = [id("lighthouse"); DECK];
    let mut game = Riptide::new(lib(), [&deck, &deck], 0, 7);
    for player in &mut game.players {
        player.hand.clear();
        for land in 0..LANDS {
            player.lands[land] = if lib().basic[land] { 9 } else { 0 };
        }
        player.open = player.lands;
    }
    (game.step, game.turn) = (Step::Main, 5);
    game
}
impl Riptide {
    fn hand(mut self, seat: usize, cards: &[&str]) -> Self {
        for card in cards {
            self.take(seat, id(card), false);
        }
        self
    }
    fn table(mut self, seat: usize, cards: &[&str]) -> Self {
        for card in cards {
            self.uids += 1;
            let mut perm = Perm::new(self.uids, id(card), self.card(id(card)));
            perm.fresh = false;
            self.players[seat].field.push(perm);
        }
        self.refresh();
        self
    }
    fn uid(&self, card: &str) -> u16 {
        let mut all = self.players.iter().flat_map(|p| p.field.iter());
        let found = all.find(|p| p.def == id(card));
        found
            .unwrap_or_else(|| panic!("no {card} on the table"))
            .uid
    }
    fn at(&self, card: &str) -> Who {
        Who::Card(self.uid(card))
    }
    fn has(&self, card: &str) -> bool {
        (self.players.iter()).any(|p| p.field.iter().any(|p| p.def == id(card)))
    }
    fn legal(&self) -> Vec<Action> {
        let mut out = vec![];
        self.actions(&mut out);
        out
    }
    /// Play a move that must be legal.
    fn play(&mut self, action: Action) -> Vec<Event> {
        let legal = self.legal();
        assert!(legal.contains(&action), "{action:?} is not in {legal:?}");
        let mut log = vec![];
        self.apply(action, &mut log);
        log
    }
    fn cast(&mut self, card: &str, aims: &[Who]) -> Vec<Event> {
        let me = usize::from(self.actor().unwrap());
        let at = self.players[me].hand.iter().position(|c| c.def == id(card));
        let aims = [aims.first().copied(), aims.get(1).copied()];
        self.play(Action::Cast(at.expect("not in hand") as u8, aims))
    }
    fn top(&self) -> Who {
        Who::Item(self.stack.last().expect("nothing on the stack").uid)
    }
    /// Attack with all of these and let every answer be until blocks.
    fn attack(&mut self, cards: &[&str]) {
        while self.step != Step::Attack {
            self.play(Action::Pass);
        }
        for card in cards {
            let uid = self.uid(card);
            self.play(Action::Attack(uid));
        }
        while self.step == Step::Attack {
            self.play(Action::Pass);
        }
    }
    fn block(&mut self, pairs: &[(&str, &str)]) {
        while self.step == Step::Charge {
            self.play(Action::Pass);
        }
        for (blocker, attacker) in pairs {
            let (blocker, attacker) = (self.uid(blocker), self.uid(attacker));
            self.play(Action::Block(blocker, attacker));
        }
        if self.step == Step::Block {
            self.play(Action::Pass);
        }
    }
    fn lives(&self) -> [i16; 2] {
        [self.players[0].life, self.players[1].life]
    }
    /// Let everything be until it is this player's turn.
    fn until(&mut self, seat: u8) {
        for _ in 0..200 {
            if self.side == seat && self.step == Step::Main || self.step == Step::Over {
                return;
            }
            let action = *self.legal().first().unwrap();
            self.play(action);
        }
        panic!("the turn never came");
    }
}

#[test]
fn a_spell_waits_until_the_other_player_lets_it_be() {
    let mut game = stage()
        .hand(0, &["snapper", "snapper"])
        .hand(1, &["swallow"]);
    game.cast("snapper", &[]);
    assert_eq!((game.actor(), game.asking), (Some(1), true));
    assert!(!game.has("snapper"));
    game.play(Action::Pass);
    assert!(game.has("snapper"));
    assert_eq!(game.actor(), Some(0), "the turn goes on");
}

#[test]
fn nobody_is_asked_who_could_not_answer() {
    let mut game = stage()
        .hand(0, &["snapper", "snapper"])
        .hand(1, &["snapper"]);
    game.cast("snapper", &[]);
    assert!(game.has("snapper"));
    let mut game = stage()
        .hand(0, &["snapper", "snapper"])
        .hand(1, &["swallow"]);
    game.players[1].open = [0; LANDS];
    game.cast("snapper", &[]);
    assert!(game.has("snapper"), "no mana, no answer");
}

#[test]
fn a_countered_spell_never_happens_and_a_counter_can_be_countered() {
    let mut game = stage()
        .hand(0, &["snapper", "swallow", "deckhand"])
        .hand(1, &["swallow"]);
    game.cast("snapper", &[]);
    let snapper = game.top();
    game.cast("swallow", &[snapper]);
    assert_eq!(
        game.actor(),
        Some(0),
        "the first player may answer the answer"
    );
    let mut other = game;
    other.play(Action::Pass);
    assert!(!other.has("snapper") && other.players[0].grave.contains(&id("snapper")));
    let swallow = game.top();
    let log = game.cast("swallow", &[swallow]);
    assert!(
        log.iter()
            .any(|e| matches!(e, Event::Counter { card, .. } if *card == id("swallow")))
    );
    assert!(game.has("snapper"));
}

#[test]
fn a_soft_counter_is_paid_when_there_is_mana_left() {
    let game = |open: u8| {
        let mut game = stage().hand(0, &["snapper"]).hand(1, &["choppy"]);
        game.players[0].open = [0, 0, 0, 0, open, 0, 0, 0, 0, 0];
        game.cast("snapper", &[]);
        let snapper = game.top();
        game.cast("choppy", &[snapper]);
        game
    };
    let paid = game(6);
    assert!(paid.has("snapper"));
    assert_eq!(paid.players[0].mana(), 0);
    let lost = game(5);
    assert!(!lost.has("snapper"));
    assert_eq!(lost.players[0].mana(), 2, "it pays all or nothing");
}

#[test]
fn a_spell_without_its_target_does_nothing() {
    let mut game = stage()
        .hand(0, &["chill"])
        .hand(1, &["washaway"])
        .table(1, &["snapper"]);
    let deck = game.players[0].deck.len();
    let snapper = game.at("snapper");
    game.cast("chill", &[snapper]);
    let log = game.cast("washaway", &[snapper]);
    assert!(log.iter().any(|e| matches!(e, Event::Fizzle { .. })));
    assert_eq!(game.players[0].deck.len(), deck, "not even the card");
    assert_eq!(
        game.players[1].hand[0],
        Card {
            def: id("snapper"),
            known: true
        }
    );
}

#[test]
fn growing_in_answer_saves_a_creature() {
    let mut game = stage()
        .hand(0, &["steam", "deckhand"])
        .hand(1, &["growth"])
        .table(1, &["snapper"]);
    let snapper = game.at("snapper");
    game.cast("steam", &[snapper]);
    game.cast("growth", &[snapper]);
    let (_, p) = game.find(game.uid("snapper")).unwrap();
    assert_eq!((p.power(), p.toughness(), p.left()), (6, 6, 2));
    game.until(1);
    let (_, p) = game.find(game.uid("snapper")).unwrap();
    assert_eq!(
        (p.power(), p.left()),
        (3, 3),
        "damage and growth end together"
    );
}

#[test]
fn hexproof_in_answer_makes_a_spell_fizzle() {
    let mut game = stage()
        .hand(0, &["drown", "deckhand"])
        .hand(1, &["harbor"])
        .table(1, &["snapper", "seal"]);
    let (snapper, seal) = (game.at("snapper"), game.at("seal"));
    let aims = |who| Action::Cast(0, [Some(who), None]);
    assert!(game.legal().contains(&aims(snapper)) && !game.legal().contains(&aims(seal)));
    game.cast("drown", &[snapper]);
    game.cast("harbor", &[snapper]);
    assert!(game.has("snapper"));
}

#[test]
fn unblocked_attackers_hit_and_blocked_ones_fight() {
    let mut game = stage()
        .table(0, &["snapper", "deckhand"])
        .table(1, &["harpooner", "tender"]);
    game.attack(&["snapper", "deckhand"]);
    game.block(&[("harpooner", "deckhand")]);
    assert_eq!(game.lives(), [20, 17]);
    assert!(
        !game.has("deckhand") && game.has("harpooner"),
        "it struck first"
    );
    assert!(game.find(game.uid("snapper")).unwrap().1.tapped);
}

#[test]
fn flyers_are_stopped_by_flyers_and_reach() {
    let game = |blocker: &str| {
        let mut game = stage().table(0, &["gull"]).table(1, &[blocker]);
        game.attack(&["gull"]);
        game.step == Step::Block
    };
    assert!(!game("snapper"));
    assert!(game("spider") && game("manta"));
}

#[test]
fn menace_takes_two() {
    let mut one = stage().table(0, &["raider"]).table(1, &["snapper"]);
    one.attack(&["raider"]);
    assert_eq!(one.lives(), [20, 16], "a single blocker is not even asked");
    let two = || {
        let mut game = stage()
            .table(0, &["raider"])
            .table(1, &["snapper", "spider"]);
        game.attack(&["raider"]);
        game
    };
    let mut game = two();
    game.block(&[("snapper", "raider"), ("spider", "raider")]);
    assert!(!game.has("raider"));
    let mut game = two();
    game.block(&[("snapper", "raider")]);
    assert_eq!(game.lives(), [20, 16], "half a block is none");
}

#[test]
fn trample_deathtouch_and_lifelink() {
    let mut game = stage().table(0, &["walrus"]).table(1, &["snapper"]);
    game.attack(&["walrus"]);
    game.block(&[("snapper", "walrus")]);
    assert_eq!(game.lives(), [20, 18]);

    let mut game = stage().table(0, &["oldwhale"]).table(1, &["urchin"]);
    game.attack(&["oldwhale"]);
    game.block(&[("urchin", "oldwhale")]);
    assert!(!game.has("oldwhale") && !game.has("urchin"));

    let mut game = stage().table(0, &["siren"]).table(1, &["tender"]);
    game.attack(&["siren"]);
    game.block(&[("tender", "siren")]);
    assert_eq!(game.lives(), [23, 20], "all of the damage counts");
}

#[test]
fn a_surprise_blocker_and_a_trick_after_blocks() {
    let mut game = stage()
        .hand(0, &["growth"])
        .hand(1, &["eel"])
        .table(0, &["snapper"]);
    game.attack(&["snapper"]);
    assert_eq!((game.step, game.actor()), (Step::Charge, Some(1)));
    game.cast("eel", &[]);
    game.play(Action::Pass);
    game.block(&[("eel", "snapper")]);
    assert_eq!((game.step, game.actor()), (Step::Clash, Some(0)));
    let snapper = game.at("snapper");
    game.cast("growth", &[snapper]);
    assert!(game.has("snapper") && !game.has("eel"));
}

#[test]
fn a_blocked_attacker_stays_blocked() {
    let mut game = stage()
        .hand(1, &["washaway"])
        .table(0, &["snapper"])
        .table(1, &["tender"]);
    game.attack(&["snapper"]);
    game.block(&[("tender", "snapper")]);
    let tender = game.at("tender");
    game.cast("washaway", &[tender]);
    assert_eq!(game.lives(), [20, 20]);
    assert!(game.has("snapper"));
}

#[test]
fn fog_stops_a_whole_attack() {
    let mut game = stage().hand(1, &["fog"]).table(0, &["walrus", "sealion"]);
    game.attack(&["walrus", "sealion"]);
    game.cast("fog", &[]);
    assert_eq!(game.lives(), [20, 20]);
    assert_eq!(
        game.players[1].hand.len(),
        2,
        "one from the fog, one for the turn"
    );
}

#[test]
fn the_frozen_and_the_becalmed_stay_put() {
    let mut game = stage()
        .hand(0, &["chill", "becalmed"])
        .table(1, &["snapper", "spider"]);
    let (snapper, spider) = (game.at("snapper"), game.at("spider"));
    game.cast("chill", &[snapper]);
    game.cast("becalmed", &[spider]);
    game.until(1);
    assert!(
        game.find(game.uid("snapper")).unwrap().1.tapped,
        "for one turn"
    );
    assert!(!game.players[1].field.iter().any(Perm::may_attack));
    game.until(0);
    game.until(1);
    let may: Vec<_> = game.players[1]
        .field
        .iter()
        .filter(|p| p.may_attack())
        .collect();
    assert_eq!(may.len(), 1);
    assert_eq!(may[0].def, id("snapper"));
}

#[test]
fn an_enchantment_leaves_with_its_creature_and_its_help_with_it() {
    let mut game = stage()
        .hand(0, &["becalmed", "drown", "deckhand"])
        .table(1, &["snapper"]);
    let snapper = game.at("snapper");
    game.cast("becalmed", &[snapper]);
    game.cast("drown", &[snapper]);
    assert!(!game.has("becalmed") && game.players[0].grave.contains(&id("becalmed")));

    let game = stage()
        .table(0, &["fullsail", "fullsail", "deckhand"])
        .table(1, &["deckhand"]);
    let powers: Vec<_> = (0..2)
        .map(|s| game.players[s].creatures().next().unwrap().power())
        .collect();
    assert_eq!(powers, [4, 2]);
}

#[test]
fn abilities_go_off_and_ask_for_a_target() {
    let mut game = stage()
        .hand(0, &["captain", "deckhand"])
        .table(1, &["snapper", "spider"]);
    game.cast("captain", &[]);
    assert!(matches!(game.choice, Choice::Aim(_)));
    assert_eq!(game.legal().len(), 2);
    game.play(Action::Pick(1));
    assert!(game.find(game.uid("spider")).unwrap().1.tapped);

    let mut game = stage()
        .hand(0, &["captain", "deckhand"])
        .table(1, &["seal"]);
    game.cast("captain", &[]);
    assert!(
        !game.players[1].field[0].tapped,
        "nothing to aim at, nothing happens"
    );

    let mut game = stage()
        .hand(0, &["drown", "deckhand"])
        .table(1, &["skeleton"]);
    let skeleton = game.at("skeleton");
    game.cast("drown", &[skeleton]);
    assert_eq!(game.lives(), [18, 20]);
}

#[test]
fn an_ability_can_be_used_in_answer() {
    let mut game = stage()
        .hand(0, &["drown", "deckhand"])
        .table(1, &["powdermonkey"])
        .table(0, &["deckhand"]);
    let monkey = game.at("powdermonkey");
    game.cast("drown", &[monkey]);
    let uid = game.uid("powdermonkey");
    let log = game.play(Action::Use(uid, [Some(game.at("deckhand")), None]));
    assert!(!game.has("deckhand") && !game.has("powdermonkey"));
    assert!(log.iter().any(|e| matches!(e, Event::Fizzle { .. })));
}

#[test]
fn casting_wakes_the_ones_that_care() {
    let mut game = stage()
        .hand(0, &["flare", "deckhand"])
        .hand(1, &["swallow"])
        .table(0, &["stoker", "mantis"]);
    game.cast("flare", &[Who::Player(1)]);
    game.play(Action::Pass);
    game.play(Action::Pass);
    assert_eq!(
        game.lives(),
        [20, 19],
        "Stoker comes before the spell itself"
    );
    let flare = game.top();
    game.cast("swallow", &[flare]);
    assert_eq!(game.lives(), [20, 19]);
    assert_eq!(game.find(game.uid("mantis")).unwrap().1.power(), 3);
}

#[test]
fn both_players_can_choose() {
    let mut game = stage()
        .hand(0, &["straw", "pressgang", "deckhand"])
        .hand(1, &["snapper", "spider", "sealion"])
        .table(1, &["snapper", "spider"]);
    game.cast("straw", &[]);
    assert_eq!((game.choice, game.actor()), (Choice::Sacrifice, Some(1)));
    game.play(Action::Pick(1));
    assert!(game.has("snapper") && !game.has("spider"));
    game.cast("pressgang", &[]);
    assert_eq!((game.choice, game.actor()), (Choice::Discard(2), Some(1)));
    game.play(Action::Pick(2));
    game.play(Action::Pick(0));
    assert_eq!(game.players[1].hand[0].def, id("spider"));
    assert_eq!(game.actor(), Some(0));
}

#[test]
fn sounding_keeps_or_sinks_each_card() {
    let mut game = stage().hand(0, &["soundings"]);
    let deck = &mut game.players[0].deck;
    let n = deck.len();
    (deck[n - 1], deck[n - 2], deck[n - 3]) = (id("eel"), id("drown"), id("walrus"));
    game.cast("soundings", &[]);
    let mut other = game;
    game.play(Action::Pick(1));
    game.play(Action::Pick(0));
    assert_eq!(game.players[0].hand[0].def, id("drown"));
    assert_eq!(game.players[0].deck[0], id("eel"));
    assert_eq!((game.players[0].top, game.players[0].sunk), (0, 1));
    other.play(Action::Pick(0));
    other.play(Action::Pick(1));
    assert_eq!(other.players[0].hand[0].def, id("eel"));
    assert_eq!(other.players[0].deck[0], id("drown"));
}

#[test]
fn a_turn_ends_with_seven_cards() {
    let nine = [
        "sleeper", "walrus", "drake", "snapper", "spider", "gull", "eel", "hulk", "siren",
    ];
    let mut game = stage().hand(0, &nine);
    while game.choice == Choice::None {
        game.play(Action::Pass);
    }
    assert_eq!(game.choice, Choice::Discard(2));
    game.play(Action::Pick(0));
    game.play(Action::Pick(0));
    assert_eq!((game.players[0].hand.len(), game.side), (7, 1));
}

#[test]
fn an_empty_deck_loses_on_the_next_draw() {
    let mut game = stage();
    game.players[1].deck.clear();
    game.hand(0, &["snapper"]).until(1);
    let mut game = stage().hand(0, &["breath", "snapper"]);
    game.players[0].deck.clear();
    game.cast("breath", &[]);
    assert_eq!(game.outcome, Outcome::Won(1));
}

#[test]
fn hands_can_be_changed_before_the_first_turn() {
    let deck = &lib().decks[0].cards;
    let mut game = Riptide::new(lib(), [deck, deck], 1, 3);
    assert_eq!(game.actor(), Some(1));
    game.play(Action::Again);
    game.play(Action::Again);
    assert_eq!(game.players[1].hand.len(), HAND - 2);
    assert_eq!(game.legal(), [Action::Keep]);
    game.play(Action::Keep);
    assert_eq!(game.actor(), Some(0));
    let log = game.play(Action::Keep);
    assert_eq!(log[0], Event::Turn { seat: 1, turn: 1 });
    let drew = |e: &&Event| matches!(e, Event::Draw { seat: 1, .. });
    assert_eq!(log.iter().find(drew), None, "whoever begins draws nothing");
}

#[test]
fn paying_keeps_what_the_hand_needs() {
    let mut game = stage().hand(0, &["snapper", "drown"]);
    let land = |name: &str| usize::from(lib().card(id(name)).land);
    let mut open = [0; LANDS];
    (open[land("shipwreck")], open[land("forest")]) = (3, 3);
    game.players[0].open = open;
    game.cast("snapper", &[]);
    assert!(game.affords(0, &lib().card(id("drown")).cost));
    // Lands of two colors are the last to go.
    (open[land("shipwreck")], open[land("abyss")]) = (2, 2);
    game.players[0].open = open;
    game.cast("drown", &[game.at("snapper")]);
    assert_eq!(game.players[0].open[land("abyss")], 2);
}

#[test]
fn a_position_stays_small_enough_to_copy_freely() {
    assert!(size_of::<Riptide>() <= 3584, "{}", size_of::<Riptide>());
}

/// Play every pair of decks at random and check the books after every move.
#[test]
fn whole_matches_follow_the_rules() {
    let mut rng = StdRng::seed_from_u64(5);
    let (mut ended, mut decisions) = (0, 0);
    let mut seen = std::collections::HashSet::new();
    for seed in 0..200 {
        let decks = [0, 1].map(|_| &*lib().decks[rng.random_range(0..5)].cards);
        let mut game = Riptide::new(lib(), decks, (seed % 2) as u8, seed);
        let mut exiled = 0;
        while let Some(seat) = game.actor() {
            let legal = game.legal();
            assert!(!legal.is_empty(), "{game:?}");
            assert!(
                legal.len() > 1 || game.step == Step::Opening,
                "no choice in {:?}",
                game.step
            );
            for (i, a) in legal.iter().enumerate() {
                assert!(!legal[..i].contains(a), "{a:?} twice");
            }
            // Passing is a third as likely, so that things happen.
            let mut at = rng.random_range(0..legal.len());
            if legal[at] == Action::Pass {
                at = rng.random_range(0..legal.len());
            }
            let log = game.play(legal[at]);
            decisions += 1;
            for event in &log {
                seen.insert(std::mem::discriminant(event));
                if let Event::Exile { card, .. } = event {
                    exiled += usize::from(!lib().card(*card).token);
                }
            }
            let mut cards = exiled;
            for player in &game.players {
                cards += player.hand.len() + player.deck.len() + player.grave.len();
                cards += usize::from(player.land());
                cards += player
                    .field
                    .iter()
                    .filter(|p| !lib().card(p.def).token)
                    .count();
                assert!(player.open.iter().zip(&player.lands).all(|(a, b)| a <= b));
                for p in player.field.iter() {
                    assert!(p.attacking || !p.blocked);
                    assert!(
                        !p.creature()
                            || p.left() > 0
                            || game.running.is_some()
                            || game.actor().is_none()
                    );
                }
            }
            cards += game.stack.iter().filter(|i| i.ability.is_none()).count();
            cards += usize::from(game.running.is_some_and(|(i, _)| i.ability.is_none()));
            assert_eq!(cards, 2 * DECK, "{seat} {:?} {log:?}", legal[at]);
        }
        ended += usize::from(game.outcome != Outcome::Draw);
    }
    assert!(ended > 190, "{ended} of 200 had a winner");
    assert!(decisions > 10_000);
    assert!(
        seen.len() >= 27,
        "only {} kinds of events happened",
        seen.len()
    );
}

#[test]
fn every_card_is_in_a_deck_or_made_by_one() {
    let made = |id| {
        let lists = lib().cards.iter().flat_map(|c| {
            std::iter::once(&c.effects).chain(c.abilities.iter().map(|a| &a.effects))
        });
        (lists.flatten()).any(|e| matches!(e.act, Act::Token { card, .. } if card.id == id))
    };
    for (i, card) in lib().cards.iter().enumerate() {
        let id = CardId(i as u16);
        let decks = lib().decks.iter().any(|d| d.cards.contains(&id));
        assert!(decks || made(id), "{} is never seen", card.name);
        assert!(
            card.abilities
                .iter()
                .filter(|a| a.when == When::Use)
                .count()
                < 2
        );
    }
}
