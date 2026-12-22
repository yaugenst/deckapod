use super::{
    arena::{Bot, think},
    moments::{Recap, Story, win},
    rules::Event,
    style::Style,
    *,
};
use crate::search::{Game, Search, Settings};
use rand::{SeedableRng, rngs::StdRng};
use std::mem::size_of;

fn id(key: &str) -> CardId {
    id_in(Library::standard(), key)
}
fn id_in(lib: &Library, key: &str) -> CardId {
    let i = lib.cards.iter().position(|c| c.key == key);
    CardId(i.unwrap_or_else(|| panic!("no card {key}")) as u16)
}

/// Seat 0 to move on an empty table with ten mana and a stacked deck.
fn table() -> Duel {
    table_of(Library::standard(), "old_snapper")
}
fn table_of(lib: &'static Library, filler: &str) -> Duel {
    let mut g = Duel::new(lib, [0, 1], 0, 1);
    g.apply(Action::Keep(0b111), &mut ());
    g.apply(Action::Keep(0b1111), &mut ());
    assert_eq!(g.players[1].armor, lib.head_start);
    for p in &mut g.players {
        p.armor = 0;
        p.hand.clear();
        p.deck.clear();
        for _ in 0..10 {
            p.deck.push(id_in(lib, filler));
        }
        (p.mana, p.crystals) = (10, 10);
    }
    g
}

fn put(g: &mut Duel, seat: u8, key: &str) -> u16 {
    let def = id_in(g.lib, key);
    g.next += 1;
    let unit = Unit::new(g.next, &g.lib[def], def);
    assert!(g.player_mut(seat).board.push(unit));
    g.refresh();
    unit.uid
}

fn cast(g: &mut Duel, key: &str, target: Option<Who>) -> Vec<Event> {
    let seat = g.side;
    let card = Card::new(id_in(g.lib, key), Origin::Deck);
    g.player_mut(seat).hand.push(card);
    let i = g.player(seat).hand.len() as u8 - 1;
    let mut log = vec![];
    let end = g.player(seat).board.len() as u8;
    g.play(Action::Play(i, target, end), &mut log)
        .unwrap_or_else(|e| panic!("{key}: {e}"));
    log
}

fn act(g: &mut Duel, action: Action) {
    g.play(action, &mut ()).unwrap();
}
fn body(g: &Duel, uid: u16) -> Option<(i16, i16)> {
    let (seat, slot) = g.find(uid)?;
    Some((g.power(seat, slot), g.player(seat).board[slot].health))
}
fn board(g: &Duel, seat: u8) -> Vec<&str> {
    let keys = g.player(seat).board.iter();
    keys.map(|u| g.lib[u.def].key.as_str()).collect()
}
fn legal(g: &Duel) -> Vec<Action> {
    let mut out = vec![];
    g.actions(&mut out);
    out
}

#[test]
fn combat_is_simultaneous_and_spends_the_attack() {
    let mut g = table();
    let (a, b) = (put(&mut g, 0, "surgeon"), put(&mut g, 1, "harpooner"));
    act(&mut g, Action::Attack(Who::Unit(a), Who::Unit(b)));
    assert_eq!((body(&g, a), body(&g, b)), (None, None));
    let c = put(&mut g, 0, "surgeon");
    act(&mut g, Action::Attack(Who::Unit(c), Who::Hero(1)));
    assert_eq!(g.players[1].health, 27);
    assert!(
        g.play(Action::Attack(Who::Unit(c), Who::Hero(1)), &mut ())
            .is_err()
    );
}

#[test]
fn guards_block_and_stealth_hides() {
    let mut g = table();
    let a = put(&mut g, 0, "surgeon");
    let hidden = put(&mut g, 1, "ambusher");
    let attack = |t| Action::Attack(Who::Unit(a), t);
    assert!(!legal(&g).contains(&attack(Who::Unit(hidden))));
    assert!(legal(&g).contains(&attack(Who::Hero(1))));
    let guard = put(&mut g, 1, "reef_sentry");
    assert!(!legal(&g).contains(&attack(Who::Hero(1))));
    assert!(legal(&g).contains(&attack(Who::Unit(guard))));
    g.players[0].hand.push(Card::new(id("spark"), Origin::Deck));
    assert!(!legal(&g).contains(&Action::Play(0, Some(Who::Unit(hidden)), 0)));
    // Attacking gives the hidden unit away. Area effects never needed to aim.
    act(&mut g, Action::End);
    act(&mut g, Action::Attack(Who::Unit(hidden), Who::Hero(0)));
    assert!(!g.unit(hidden).unwrap().keys.contains(Keys::STEALTH));
}

#[test]
fn rush_reaches_units_and_charge_reaches_anyone() {
    let mut g = table();
    let target = put(&mut g, 1, "surgeon");
    cast(&mut g, "manta", None);
    cast(&mut g, "sand_flea", None);
    cast(&mut g, "surgeon", Some(Who::Hero(0)));
    let [rush, charge, slow] = [0, 1, 2].map(|i| g.players[0].board[i].uid);
    let can = |uid, who| legal(&g).contains(&Action::Attack(Who::Unit(uid), who));
    assert!(can(rush, Who::Unit(target)) && !can(rush, Who::Hero(1)));
    assert!(can(charge, Who::Unit(target)) && can(charge, Who::Hero(1)));
    assert!(!can(slow, Who::Unit(target)) && !can(slow, Who::Hero(1)));
}

#[test]
fn shells_venom_and_drain_change_damage() {
    let mut g = table();
    let shell = put(&mut g, 0, "pebble_crab");
    let venom = put(&mut g, 1, "anemone");
    act(&mut g, Action::Attack(Who::Unit(shell), Who::Unit(venom)));
    let health = g.lib[id("anemone")].health;
    // The shell absorbs the blow, venom included.
    assert_eq!(
        (body(&g, shell), body(&g, venom)),
        (Some((1, 1)), Some((1, health - 1)))
    );
    g.players[0].health = 10;
    let orca = put(&mut g, 0, "orca");
    act(&mut g, Action::Attack(Who::Unit(orca), Who::Unit(venom)));
    assert_eq!((body(&g, orca), body(&g, venom)), (None, None));
    assert_eq!(g.players[0].health, 16);
}

#[test]
fn deaths_settle_together_and_then_trigger_in_order() {
    let mut g = table();
    put(&mut g, 0, "deckhand");
    let ferryman = put(&mut g, 0, "ferryman");
    put(&mut g, 0, "hermit");
    put(&mut g, 1, "treasure_diver");
    cast(&mut g, "whirlpool", None);
    // Regrowth takes its place first. Death effects then resolve in order.
    assert_eq!(board(&g, 0), ["hermit", "ghost"]);
    assert_eq!(body(&g, ferryman), None);
    assert_eq!(g.players[0].board[0].health, 1);
    assert_eq!(g.players[1].hand.len(), 1);
    // The second death of a regrown unit is final.
    g.players[0].mana = 10;
    cast(&mut g, "whirlpool", None);
    assert!(board(&g, 0).is_empty());
}

#[test]
fn a_witness_to_a_death_grows_and_auras_follow_the_board() {
    let mut g = table();
    let ferryman = put(&mut g, 0, "ferryman");
    let before = body(&g, ferryman).unwrap();
    let flea = put(&mut g, 0, "sand_flea");
    let sergeant = put(&mut g, 0, "sergeant");
    let crab = put(&mut g, 0, "pebble_crab");
    assert_eq!(
        (body(&g, crab), body(&g, flea)),
        (Some((2, 1)), Some((1, 1)))
    );
    cast(&mut g, "plank", Some(Who::Unit(sergeant)));
    assert_eq!(body(&g, crab), Some((1, 1)));
    assert_eq!(body(&g, ferryman), Some((before.0 + 1, before.1 + 1)));
    assert_eq!(g.players[0].hand.len(), 2);
    let drummer = put(&mut g, 0, "drummer");
    assert_eq!(
        (body(&g, crab), body(&g, flea)),
        (Some((2, 1)), Some((1, 1)))
    );
    cast(&mut g, "sea_witch", Some(Who::Unit(drummer)));
    assert_eq!(body(&g, crab), Some((1, 1)));
}

#[test]
fn triggers_follow_spells_and_costs_follow_auras() {
    let mut g = table();
    put(&mut g, 0, "storm_jelly");
    put(&mut g, 0, "weather_witch");
    assert_eq!(g.price(0, &Card::new(id("lightning"), Origin::Deck)), 3);
    assert_eq!(g.price(0, &Card::new(id("kraken"), Origin::Deck)), 9);
    cast(&mut g, "lightning", Some(Who::Hero(1)));
    assert_eq!((g.players[1].health, g.players[0].mana), (23, 7));
    assert_eq!(g.price(0, &Card::new(id("spark"), Origin::Deck)), 0);
}

#[test]
fn choices_suspend_and_resume_a_card() {
    let mut g = table();
    cast(&mut g, "deep_current", None);
    assert_eq!(g.phase, Phase::Choice);
    assert_eq!(legal(&g), [Action::Pick(0), Action::Pick(1)]);
    g.players[0].crystals = 5;
    let mut other = g;
    act(&mut g, Action::Pick(0));
    assert_eq!((g.phase, g.players[0].crystals), (Phase::Main, 6));
    act(&mut other, Action::Pick(1));
    assert_eq!(
        (other.players[0].crystals, other.players[0].hand.len()),
        (5, 2)
    );
    cast(&mut g, "cartographer", None);
    let Offer::Cards(offer, _) = g.offer else {
        panic!("no offer")
    };
    assert_eq!(offer.len(), 3);
    act(&mut g, Action::Pick(2));
    assert_eq!(g.players[0].hand[0].def, offer[2]);
}

#[test]
fn turns_refresh_mana_thaw_units_and_end_fleeting_attack() {
    let mut g = table();
    g.players[1].crystals = 3;
    let mine = put(&mut g, 0, "surgeon");
    let theirs = put(&mut g, 1, "surgeon");
    cast(&mut g, "stampede", None);
    assert_eq!(body(&g, mine), Some((5, 3)));
    cast(&mut g, "cold_snap", None);
    act(&mut g, Action::End);
    assert_eq!(body(&g, mine), Some((3, 3)));
    assert_eq!((g.side, g.players[1].mana), (1, 4));
    assert!(!legal(&g).iter().any(|a| matches!(a, Action::Attack(..))));
    act(&mut g, Action::End);
    assert!(!g.unit(theirs).unwrap().frozen);
}

#[test]
fn fatigue_grows_and_a_full_hand_burns() {
    let mut g = table();
    g.players[0].deck.clear();
    cast(&mut g, "read_tides", None);
    assert_eq!((g.players[0].health, g.players[0].fatigue), (27, 2));
    let mut g = table();
    for _ in 0..9 {
        g.players[0].hand.push(Card::default());
    }
    let log = cast(&mut g, "read_tides", None);
    assert_eq!(g.players[0].hand.len(), HAND);
    assert!(log.iter().any(|e| matches!(e, Event::Burn { seat: 0, .. })));
}

#[test]
fn both_heroes_can_fall_at_once() {
    let mut g = table();
    (g.players[0].health, g.players[1].health) = (2, 1);
    g.players[0].power = id("power_toll");
    act(&mut g, Action::Power(None));
    assert_eq!(g.outcome, Outcome::Won(1));
    assert!(legal(&g).is_empty());
    assert_eq!(g.actor(), None);
}

/// Random play reaches odd corners. Check what must hold in all of them.
#[test]
fn random_matches_always_finish_in_a_consistent_state() {
    let mut rng = StdRng::seed_from_u64(9);
    for seed in 0..600 {
        let lib = [Library::standard(), gauntlet()][seed as usize % 2];
        let n = lib.decks.len();
        let decks = [seed as usize / 2 % n, (seed as usize / 8) % n];
        let mut g = Duel::new(lib, decks, (seed % 2) as u8, seed);
        let mut steps = 0;
        while g.actor().is_some() {
            let actions = legal(&g);
            assert!(!actions.is_empty());
            let mut keys: Vec<_> = actions.iter().map(|&a| g.key(a)).collect();
            keys.sort_unstable();
            let action = Bot::Random.choose(&g, &mut rng).0;
            let mut log = vec![];
            g.play(action, &mut log).unwrap();
            if g.phase == Phase::Main {
                assert!(g.tasks.is_empty());
            }
            for p in &g.players {
                assert!(p.mana <= CRYSTALS && p.armor >= 0 && p.health <= HEALTH);
                for u in p.board.iter() {
                    assert!(g.phase == Phase::Choice || (u.health > 0 && u.health <= u.max));
                }
            }
            steps += 1;
            assert!(steps < 5000);
        }
        assert_ne!(g.outcome, Outcome::Open);
    }
}

#[test]
fn redealing_changes_only_what_a_seat_cannot_see() {
    let lib = Library::standard();
    for seed in 0..40 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut g = Duel::new(lib, [2, 3], 0, seed);
        for _ in 0..40 {
            if g.actor().is_none() {
                break;
            }
            let action = Bot::Instinct.choose(&g, &mut rng).0;
            g.apply(action, &mut ());
        }
        let mut guess = g;
        guess.redeal(0, &mut rng);
        assert_eq!(guess.players[0].hand, g.players[0].hand);
        for (a, b) in g.players.iter().zip(&guess.players) {
            assert_eq!(a.board, b.board);
            assert_eq!((a.hand.len(), a.deck.len()), (b.hand.len(), b.deck.len()));
            let known = |p: &Player| -> Vec<_> {
                let known = p.hand.iter().filter(|c| c.origin == Origin::Known);
                known.map(|c| c.def).collect()
            };
            assert_eq!(known(a), known(b));
            let pool = |p: &Player| {
                let hand = p.hand.iter().filter(|c| c.origin == Origin::Deck);
                let mut all: Vec<_> = hand.map(|c| c.def).chain(p.deck.iter().copied()).collect();
                all.sort_unstable();
                all
            };
            assert_eq!(pool(a), pool(b));
        }
    }
}

/// The strongest statement about fairness: swap the hidden cards for others
/// and the computer thinks exactly the same thoughts.
#[test]
fn the_computer_cannot_react_to_cards_it_should_not_see() {
    let mut rng = StdRng::seed_from_u64(3);
    let mut g = Duel::new(Library::standard(), [0, 1], 0, 12);
    while g.turn < 9 {
        let action = Bot::Instinct.choose(&g, &mut rng).0;
        g.apply(action, &mut ());
    }
    oblivious(g, &mut rng);
    // The same with a secret on the table.
    let mut g = Duel::new(gauntlet(), [0, 1], 0, 12);
    while g
        .actor()
        .is_some_and(|s| g.player(1 - s).secrets.is_empty())
    {
        let action = Bot::Instinct.choose(&g, &mut rng).0;
        g.apply(action, &mut ());
    }
    assert!(g.outcome == Outcome::Open && g.phase == Phase::Main);
    oblivious(g, &mut rng);
}
fn oblivious(g: Duel, rng: &mut StdRng) {
    let seat = usize::from(g.side);
    let mut other = g;
    other.redeal(seat, rng);
    assert_ne!(other.players[1 - seat].hand, g.players[1 - seat].hand);
    let lines = |g: Duel| {
        let mut search = Search::new(g, seat, 5, Settings::default());
        search.run(400);
        let lines = search.lines();
        let lines = lines.iter().map(|l| (g.key(l.action), l.visits, l.value));
        lines.collect::<Vec<_>>()
    };
    assert_eq!(lines(g), lines(other));
}

#[test]
fn the_computer_takes_a_win_and_blocks_a_loss() {
    let mut g = table();
    let a = put(&mut g, 0, "sand_flea");
    g.players[1].health = 3;
    g.players[0].hand.push(Card::new(id("spark"), Origin::Deck));
    let mut wins = g;
    while wins.outcome == Outcome::Open {
        let action = think(&wins, 400, 1, Settings::default())[0].action;
        assert_ne!(action, Action::End, "Missed a win on the board");
        wins.apply(action, &mut ());
    }
    assert_eq!(wins.outcome, Outcome::Won(0));
    // Facing lethal, the guard has to come down.
    let mut g = table();
    g.players[0].health = 5;
    g.players[0].mana = 2;
    put(&mut g, 1, "orca");
    for key in ["mudskipper", "reef_sentry"] {
        g.players[0].hand.push(Card::new(id(key), Origin::Deck));
    }
    let action = think(&g, 2000, 1, Settings::default())[0].action;
    assert_eq!(action, Action::Play(1, None, 0));
    assert_ne!(a, 0);
}

#[test]
fn a_position_stays_small_enough_to_copy_freely() {
    assert!(size_of::<Duel>() <= 3072, "{}", size_of::<Duel>());
}
/// Cards made to exercise the rules that Low Tide does not use.
fn gauntlet() -> &'static Library {
    static SET: std::sync::OnceLock<Library> = std::sync::OnceLock::new();
    SET.get_or_init(|| Library::parse(include_str!("../../cards/test-rules.json")).unwrap())
}
fn arena() -> Duel {
    table_of(gauntlet(), "plain")
}
fn hide(g: &mut Duel, seat: u8, key: &str) {
    let card = Card::new(id_in(g.lib, key), Origin::Deck);
    assert!(g.player_mut(seat).secrets.push(card));
}
fn strike(g: &mut Duel, from: Who, to: Who) {
    act(g, Action::Attack(from, to));
}

#[test]
fn heroes_fight_with_weapons_until_they_break() {
    let mut g = arena();
    let foe = put(&mut g, 1, "plain");
    let me = Who::Hero(0);
    assert!(!legal(&g).contains(&Action::Attack(me, Who::Unit(foe))));
    cast(&mut g, "axe", None);
    strike(&mut g, me, Who::Unit(foe));
    assert_eq!((body(&g, foe), g.players[0].health), (None, 28));
    assert_eq!(g.players[0].weapon.durability, 1);
    assert!(g.play(Action::Attack(me, Who::Hero(1)), &mut ()).is_err());
    // A new weapon destroys the old one, and its last words still count.
    cast(&mut g, "last_word", None);
    let foe = put(&mut g, 1, "plain");
    cast(&mut g, "axe", None);
    assert_eq!(body(&g, foe), Some((2, 2)));
    // Weapons rest on the other side's turn, so attacking a hero is free.
    act(&mut g, Action::End);
    assert_eq!((g.swing(0), g.players[0].armed()), (0, true));
    strike(&mut g, Who::Unit(foe), me);
    assert_eq!((g.players[0].health, body(&g, foe)), (26, Some((2, 2))));
    cast(&mut g, "ooze", None);
    assert!(!g.players[0].armed());
}

#[test]
fn auras_give_and_take_health_and_follow_places() {
    let mut g = arena();
    let plain = put(&mut g, 0, "plain");
    let elder = put(&mut g, 0, "elder");
    assert_eq!(body(&g, plain), Some((3, 4)));
    cast(&mut g, "bolt", Some(Who::Unit(plain)));
    assert_eq!(body(&g, plain), Some((3, 1)));
    // Losing the bonus cannot kill, it only lowers the limit.
    cast(&mut g, "sheepify", Some(Who::Unit(elder)));
    assert_eq!(body(&g, plain), Some((2, 1)));
    let mut g = arena();
    let [a, b] = [0, 1].map(|_| put(&mut g, 0, "plain"));
    let card = Card::new(id_in(g.lib, "standard"), Origin::Deck);
    g.players[0].hand.push(card);
    act(&mut g, Action::Play(0, None, 1));
    assert_eq!(board(&g, 0), ["plain", "standard", "plain"]);
    assert_eq!((body(&g, a), body(&g, b)), (Some((4, 3)), Some((4, 3))));
    let smith = put(&mut g, 0, "smith");
    cast(&mut g, "axe", None);
    assert_eq!(g.swing(0), 3);
    cast(&mut g, "ambush", Some(Who::Unit(smith)));
    // Combo: the axe came first, so the smith took four and died.
    assert_eq!((body(&g, smith), g.swing(0)), (None, 3));
}

#[test]
fn spells_gain_focus_lock_mana_and_cannot_aim_at_the_elusive() {
    let mut g = arena();
    put(&mut g, 0, "sage");
    let ghost = put(&mut g, 1, "ghostly");
    let elder = put(&mut g, 1, "elder");
    cast(&mut g, "bolt", Some(Who::Unit(elder)));
    assert_eq!(body(&g, elder), None);
    assert_eq!((g.players[0].owed, g.players[0].locked), (2, 0));
    let card = Card::new(id_in(g.lib, "bolt"), Origin::Deck);
    g.players[0].hand.push(card);
    assert!(!legal(&g).contains(&Action::Play(0, Some(Who::Unit(ghost)), 1)));
    g.players[0].hand.clear();
    cast(&mut g, "shards", None);
    assert_eq!(
        g.players[1].health + body(&g, ghost).map_or(0, |b| b.1),
        32 - 4
    );
    act(&mut g, Action::End);
    act(&mut g, Action::End);
    let me = &g.players[0];
    assert_eq!((me.mana, me.locked, me.owed), (8, 2, 0));
}

#[test]
fn prices_change_with_promises_and_auras() {
    let mut g = arena();
    let price = |g: &Duel, key: &str| g.price(0, &Card::new(id_in(g.lib, key), Origin::Deck));
    put(&mut g, 1, "toll");
    assert_eq!((price(&g, "plain"), price(&g, "sheepify")), (3, 4));
    cast(&mut g, "prepare", None);
    assert_eq!((price(&g, "plain"), price(&g, "sheepify")), (3, 1));
    assert_eq!(price(&g, "bolt"), 0);
    cast(&mut g, "shards", None);
    assert_eq!(price(&g, "sheepify"), 4);
}

#[test]
fn secrets_answer_what_the_enemy_does() {
    // Every enemy takes two before the blow lands.
    let mut g = arena();
    hide(&mut g, 1, "blast");
    let a = put(&mut g, 0, "sage");
    let b = put(&mut g, 0, "brute");
    strike(&mut g, Who::Unit(b), Who::Hero(1));
    assert_eq!((body(&g, a), body(&g, b)), (None, Some((5, 3))));
    assert_eq!((g.players[0].health, g.players[1].health), (28, 25));
    // An attacker that is gone never lands its blow.
    let mut g = arena();
    hide(&mut g, 1, "bounce");
    let a = put(&mut g, 0, "brute");
    strike(&mut g, Who::Unit(a), Who::Hero(1));
    assert_eq!((body(&g, a), g.players[1].health), (None, 30));
    let card = g.players[0].hand[0];
    assert_eq!((g.price(0, &card), card.origin), (6, Origin::Known));
    // The decoy takes the hit, whoever it was meant for.
    let mut g = arena();
    hide(&mut g, 1, "decoy");
    let a = put(&mut g, 0, "brute");
    strike(&mut g, Who::Unit(a), Who::Hero(1));
    assert_eq!(body(&g, a), Some((5, 4)));
    assert!(g.players[1].health == 30 && board(&g, 1).is_empty());
    // A countered spell still costs mana and a card.
    let mut g = arena();
    hide(&mut g, 1, "veto");
    cast(&mut g, "bolt", Some(Who::Hero(1)));
    assert_eq!((g.players[1].health, g.players[0].mana), (30, 9));
    cast(&mut g, "bolt", Some(Who::Hero(1)));
    assert_eq!(g.players[1].health, 27);
    let mut g = arena();
    hide(&mut g, 1, "mirror");
    cast(&mut g, "elder", None);
    assert_eq!(board(&g, 1), ["elder"]);
    hide(&mut g, 1, "revival");
    let copy = g.players[1].board[0].uid;
    cast(&mut g, "bolt", Some(Who::Unit(copy)));
    assert_eq!(
        (board(&g, 1), g.players[1].board[0].health),
        (vec!["elder"], 1)
    );
}

#[test]
fn a_ward_saves_its_hero_for_one_turn() {
    let mut g = arena();
    hide(&mut g, 1, "ward");
    g.players[1].health = 3;
    cast(&mut g, "bolt", Some(Who::Hero(1)));
    assert_eq!((g.players[1].health, g.players[1].immune), (3, true));
    let brute = put(&mut g, 0, "brute");
    assert!(!legal(&g).contains(&Action::Attack(Who::Unit(brute), Who::Hero(1))));
    act(&mut g, Action::End);
    act(&mut g, Action::End);
    strike(&mut g, Who::Unit(brute), Who::Hero(1));
    assert_eq!(g.outcome, Outcome::Won(0));
}

#[test]
fn units_change_sides_and_shapes() {
    let mut g = arena();
    let foe = put(&mut g, 1, "plain");
    cast(&mut g, "borrow", Some(Who::Unit(foe)));
    strike(&mut g, Who::Unit(foe), Who::Hero(1));
    act(&mut g, Action::End);
    assert_eq!((g.find(foe), g.players[1].health), (Some((1, 0)), 28));
    // It rested while it was lent out, and can fight for its owner again.
    assert!(legal(&g).contains(&Action::Attack(Who::Unit(foe), Who::Hero(0))));
    act(&mut g, Action::End);
    cast(&mut g, "charm", Some(Who::Unit(foe)));
    act(&mut g, Action::End);
    assert_eq!(g.find(foe).unwrap().0, 0);
    act(&mut g, Action::End);
    cast(&mut g, "copycat", Some(Who::Unit(foe)));
    assert_eq!(board(&g, 0), ["plain", "plain"]);
    cast(&mut g, "plant", None);
    g.players[0].mana = 10;
    cast(&mut g, "equalize", None);
    cast(&mut g, "sage", None);
    let hits = [g.players[0].board[0].uid, g.players[0].board[1].uid];
    for uid in hits {
        cast(&mut g, "bolt", Some(Who::Unit(uid)));
    }
    assert_eq!(board(&g, 0), ["sage", "imp", "imp"]);
}

#[test]
fn a_mode_can_ask_for_its_own_target() {
    let mut g = arena();
    let toll = put(&mut g, 1, "toll");
    cast(&mut g, "grove", None);
    assert_eq!(legal(&g), [Action::Pick(0), Action::Pick(1)]);
    act(&mut g, Action::Pick(1));
    let Offer::Aims(aims, ..) = g.offer else {
        panic!("no aims")
    };
    let i = aims.iter().position(|&w| w == Who::Unit(toll)).unwrap();
    act(&mut g, Action::Pick(i as u8));
    assert!(g.unit(toll).unwrap().silent && g.phase == Phase::Main);
}

#[test]
fn a_random_find_belongs_to_the_pool_and_stays_hidden() {
    let mut g = arena();
    g.players[1]
        .hand
        .push(Card::new(id_in(g.lib, "axe"), Origin::Deck));
    cast(&mut g, "lucky", None);
    let found = &g.lib[g.players[0].board[0].def];
    assert!(found.kind == Kind::Unit && found.cost <= 2 && !found.token);
    // The copied card was the only one in hand, so it was discarded again.
    assert!(g.players[0].hand.is_empty() && g.players[1].hand.len() == 1);
}

#[test]
fn hidden_secrets_are_guessed_among_the_secrets_left() {
    let lib = gauntlet();
    let mut rng = StdRng::seed_from_u64(5);
    let mut seen = std::collections::HashSet::new();
    for seed in 0..200 {
        let mut g = Duel::new(lib, [0, 0], 0, seed);
        let trap = |id: &CardId| lib[*id].trap.is_some();
        let i = g.players[1].deck.iter().position(trap).unwrap();
        let card = Card::new(g.players[1].deck.remove(i), Origin::Deck);
        g.players[1].secrets.push(card);
        let before = g;
        g.redeal(0, &mut rng);
        let id = g.players[1].secrets[0].def;
        assert!(lib[id].trap.is_some());
        seen.insert(id);
        let all = |g: &Duel| {
            let p = &g.players[1];
            let held = p.hand.iter().chain(p.secrets.iter()).map(|c| c.def);
            let mut all: Vec<_> = held.chain(p.deck.iter().copied()).collect();
            all.sort_unstable();
            all
        };
        assert_eq!(all(&before), all(&g));
    }
    assert_eq!(seen.len(), 4);
}

/// Follow a line of moves and collect the moments of each.
fn told(g: &mut Duel, story: &mut Story, actions: &[Action]) -> Vec<Vec<serde_json::Value>> {
    let mut out = vec![];
    for &action in actions {
        let before = *g;
        let mut events: Vec<Event> = vec![];
        g.play(action, &mut events).unwrap();
        out.push(story.watch(&before, action, false, &events, g));
    }
    out
}
fn kinds(moments: &[serde_json::Value]) -> Vec<&str> {
    moments
        .iter()
        .map(|m| m["kind"].as_str().unwrap())
        .collect()
}
fn deal(g: &mut Duel, seat: u8, key: &str) -> u8 {
    let card = Card::new(id_in(g.lib, key), Origin::Deck);
    g.player_mut(seat).hand.push(card);
    g.player(seat).hand.len() as u8 - 1
}

#[test]
fn quiet_moves_pass_without_a_word() {
    let mut g = table();
    let unit = put(&mut g, 0, "old_snapper");
    let mut story = Story::new(&g);
    let steps = [Action::Attack(Who::Unit(unit), Who::Hero(1)), Action::End];
    for moments in told(&mut g, &mut story, &steps) {
        assert!(moments.is_empty(), "{moments:?}");
    }
}

#[test]
fn a_veteran_is_missed_and_a_bad_fight_is_noticed() {
    let mut g = arena();
    let hero = put(&mut g, 0, "plain");
    g.unit_mut(hero).unwrap().attack = 9;
    g.unit_mut(hero).unwrap().health = 9;
    let foes: Vec<_> = (0..3).map(|_| put(&mut g, 1, "plain")).collect();
    let mut story = Story::new(&g);
    for &foe in &foes {
        g.unit_mut(hero).unwrap().swings = 0;
        told(
            &mut g,
            &mut story,
            &[Action::Attack(Who::Unit(hero), Who::Unit(foe))],
        );
    }
    assert!(body(&g, hero).is_some());
    let giant = put(&mut g, 1, "plain");
    g.unit_mut(giant).unwrap().attack = 9;
    g.unit_mut(giant).unwrap().health = 20;
    g.unit_mut(hero).unwrap().swings = 0;
    let last = Action::Attack(Who::Unit(hero), Who::Unit(giant));
    let moments = told(&mut g, &mut story, &[last]).remove(0);
    let fall = moments.iter().find(|m| m["kind"] == "fall").unwrap();
    assert_eq!((&fall["kills"], &fall["who"]), (&3.into(), &"you".into()));
    assert_eq!(fall["by"]["id"], format!("u{giant}"));
    let trade = moments.iter().find(|m| m["kind"] == "trade").unwrap();
    assert!(trade["gain"].as_f64() < Some(0.));
}

#[test]
fn close_calls_and_looming_defeat_are_told_once() {
    let mut g = arena();
    g.players[1].health = 7;
    let units: Vec<_> = (0..3).map(|_| put(&mut g, 0, "plain")).collect();
    for &uid in &units {
        g.unit_mut(uid).unwrap().attack = 3;
    }
    let mut story = Story::new(&g);
    let hit = |uid| Action::Attack(Who::Unit(uid), Who::Hero(1));
    let steps = [
        hit(units[0]),
        hit(units[1]),
        Action::End,
        Action::End,
        Action::End,
    ];
    let told = told(&mut g, &mut story, &steps);
    assert!(kinds(&told[0]).is_empty());
    assert_eq!(kinds(&told[1]), ["close"]);
    assert_eq!(
        (&told[1][0]["who"], &told[1][0]["health"]),
        (&"you".into(), &1.into())
    );
    assert!(kinds(&told[2]).contains(&"threat"));
    assert!(told[3..].iter().all(|m| !kinds(m).contains(&"threat")));
}

#[test]
fn the_computer_fears_a_card_without_knowing_your_hand() {
    // The computer owns the board, and one card in your list sweeps it.
    let position = |held: &str, left: &str| {
        let mut g = arena();
        for _ in 0..5 {
            let foe = put(&mut g, 1, "plain");
            g.unit_mut(foe).unwrap().attack = 5;
        }
        g.players[0].deck[0] = id_in(g.lib, left);
        deal(&mut g, 0, held);
        act(&mut g, Action::End);
        g
    };
    let mut seen = vec![];
    for (held, left) in [("quake", "plain"), ("plain", "quake")] {
        let mut g = position(held, left);
        let mut story = Story::new(&g);
        let end = told(&mut g, &mut story, &[Action::End]).remove(0);
        let fear = end.iter().find(|m| m["kind"] == "fear").unwrap();
        assert_eq!(fear["card"], serde_json::json!(id_in(g.lib, "quake")));
        seen.push(fear.clone());
        let i = g.players[0]
            .hand
            .iter()
            .position(|c| c.def == id_in(g.lib, "quake"));
        let next = match i {
            Some(i) => Action::Play(i as u8, None, 0),
            None => Action::End,
        };
        let after = told(&mut g, &mut story, &[next]).remove(0);
        let word = if i.is_some() { "dreaded" } else { "relief" };
        assert!(kinds(&after).contains(&word), "{after:?}");
    }
    assert_eq!(
        seen[0], seen[1],
        "It must not matter where the card really is"
    );
}

#[test]
fn a_sure_win_is_found_and_a_lucky_one_is_not() {
    let mut g = arena();
    g.players[1].health = 6;
    let unit = put(&mut g, 0, "plain");
    g.unit_mut(unit).unwrap().attack = 3;
    assert!(win(&g).is_none());
    deal(&mut g, 0, "bolt");
    let line = win(&g).expect("three from the unit and three from the bolt");
    let mut world = g;
    for &action in &line {
        act(&mut world, action);
    }
    assert_eq!(world.outcome, Outcome::Won(0));
    // Passing instead is what the look back finds.
    let mut recap = Recap::new(&[(g, Action::End)], false, 5);
    recap.run(200);
    recap.focus();
    recap.run(200);
    let moments = recap.moments(&|_, action| format!("{action:?}").into());
    assert_eq!(moments[0]["kind"], "missed_win");
    assert_eq!(moments[0]["private"], true);
    // A guard in the way that the bolt cannot remove as well.
    let wall = put(&mut g, 1, "plain");
    let wall = g.unit_mut(wall).unwrap();
    (wall.health, wall.keys) = (9, Keys::GUARD);
    assert!(win(&g).is_none());
}

#[test]
fn a_style_bends_instincts_only_where_it_should() {
    let mut g = arena();
    let foe = put(&mut g, 1, "plain");
    put(&mut g, 0, "plain");
    let weigh = |g: &Duel, style: Style| {
        let mut g = *g;
        g.tastes[0] = style.into();
        let actions = legal(&g);
        let mut odds = vec![];
        g.instinct(&actions, &mut odds);
        let of = |to| {
            let hit = |a: &Action| matches!(a, Action::Attack(_, who) if *who == to);
            odds[actions.iter().position(hit).expect("an attack")]
        };
        let end = actions.iter().position(|a| *a == Action::End).unwrap();
        (of(Who::Hero(1)), of(Who::Unit(foe)), odds[end])
    };
    let even = weigh(&g, Style::Even);
    let brawler = weigh(&g, Style::Brawler);
    let bouncer = weigh(&g, Style::Bouncer);
    assert!(brawler.0 > even.0 && brawler.1 < even.1);
    assert!(bouncer.0 < even.0 && bouncer.1 > even.1);
    assert!(brawler.2 == even.2 && bouncer.2 == even.2);
}
