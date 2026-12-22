use super::*;
use Character::{Hero, Minion};
use Side::{Them, Us};
use rand::RngCore;

// Synthetic stats, including deliberately exaggerated post-buff attacks.
// IDs only select a resolver. No local cards or profiles are required.
fn scenario(test: impl FnOnce(&mut World<'_>)) {
    let defs = serde_json::from_str(
        r#"[
        {"id":"CS3_020","type":"MINION","attack":16,"health":6,"mechanics":["RUSH"]},
        {"id":"TLC_EVENT_402","type":"WEAPON","cost":1,"attack":1,"durability":1},
        {"id":"TLC_603","type":"MINION","cost":1,"attack":1,"health":1},
        {"id":"CATA_130","type":"MINION","cost":1,"attack":1,"health":1},
        {"id":"JAIL_202","type":"MINION","cost":1,"attack":1,"health":1},
        {"id":"TIME_702","type":"SPELL","cost":1},
        {"id":"TIME_715","type":"SPELL","cost":5},
        {"id":"TIME_750","type":"SPELL","cost":2},
        {"id":"CATA_585","type":"SPELL","cost":1},
        {"id":"CORE_EX1_391","type":"SPELL","cost":1},
        {"id":"END_020","type":"SPELL","cost":1},
        {"id":"BE_855","type":"MINION","cost":1,"attack":2,"health":1},
        {"id":"BE_208","type":"SPELL","cost":1},
        {"id":"TIME_618","type":"MINION","attack":1,"health":1},
        {"id":"BE_287","type":"MINION","attack":1,"health":1},
        {"id":"FIR_953","type":"MINION","attack":7,"health":2,"mechanics":["RUSH"]},
        {"id":"BE_283","type":"MINION","attack":1,"health":2},
        {"id":"BE_EVENT_100","type":"SPELL","cost":5},
        {"id":"CORE_CFM_790","type":"MINION","attack":1,"health":1},
        {"id":"TTN_851","type":"SPELL"},
        {"id":"TIME_009","type":"MINION","health":2},
        {"id":"TIME_019","type":"MINION","health":1},
        {"id":"END_011","type":"SPELL"},
        {"id":"JAIL_507","type":"MINION","health":1},
        {"id":"EDR_470","type":"MINION","health":1,"cost":2,"mechanics":["TAUNT"]},
        {"id":"TEST_RATTLE","type":"MINION","health":2,"mechanics":["DEATHRATTLE"]},
        {"id":"CORE_ULD_271","type":"SPELL"},
        {"id":"TLC_436","type":"MINION","cost":4,"health":2,"costResource":"CORPSES"},
        {"id":"TEST_ARMOR","type":"SPELL","cost":2,"costResource":"ARMOR"},
        {"id":"TEST_BLOOD","type":"SPELL","cost":2,"costResource":"HEALTH"},
        {"id":"TEST_TIME","type":"SPELL","cost":0},
        {"id":"TEST_ANIMAL","type":"MINION","races":["BEAST"],"attack":1,"health":2},
        {"id":"TEST_W","type":"WEAPON","attack":2,"durability":1}
    ]"#,
    )
    .unwrap();
    let profiles = serde_json::from_str(
        r#"{
        "TEST_TIME":{"grade":"estimate","delay":1,"armor":4,"extra":{"face":2}},
        "END_011":{"grade":"direct","delay":1,"mana":1},
        "EDR_470":{"grade":"estimate","self":[0,9]}
    }"#,
    )
    .unwrap();
    let cat = Catalog::from_records(defs, vec![], profiles, &[]).unwrap();
    let pools = Pools::new(&cat);
    let mut w = World::new(&cat, &pools, [Class::Druid, Class::DeathKnight], 42);
    w[Us].mana = Mana(10);
    w[Us].crystals = Mana(10);
    test(&mut w);
}
fn card(w: &World<'_>, k: &str) -> Card {
    Card::printed(w.cat, w.cat.resolve(k).unwrap())
}
fn hold(w: &mut World<'_>, k: &str) -> HandId {
    w.receive(Us, card(w, k)).unwrap()
}
fn play(w: &mut World<'_>, k: &str) {
    let id = hold(w, k);
    w.apply(Action::Play(id, None)).unwrap();
}
fn body(w: &mut World<'_>, side: Side, a: u16, h: i32, tags: Tags) -> UnitId {
    w.summon(side, Card::token(w.cat, a, h, tags)).unwrap()
}

#[test]
fn draw_discount_counts_the_current_opposing_board() {
    scenario(|w| {
        let draw = hold(w, "TIME_715");
        let action = Action::Play(draw, None);
        w[Us].mana = Mana(3);
        w.players[0].deck = vec![card(w, "TEST_ANIMAL"); 2];
        body(w, Them, 1, 1, Tags::empty());
        assert!(w.apply(action).is_err());
        body(w, Them, 1, 1, Tags::STEALTH);
        w.apply(action).unwrap();
        assert_eq!(w[Us].mana, Mana(0));
        assert_eq!(w.players[0].hand.len(), 2);
        assert!(w.players[0].deck.is_empty());
        assert!(w.gaps.is_empty());
    });
}

#[test]
fn wounded_targets_and_excess_damage_follow_the_spell_instance() {
    scenario(|w| {
        let id = hold(w, "CATA_585");
        let a = body(w, Them, 1, 5, Tags::empty());
        let b = body(w, Them, 1, 7, Tags::empty());
        assert!(!w.view().playable(w.players[0].hand[0].card));
        w.deal(Us, Minion(a), Damage(2), Tags::empty());
        assert!(w.apply(Action::Play(id, Some(Minion(b)))).is_err());
        assert!(w.apply(Action::Play(id, Some(Hero(Them)))).is_err());
        w.apply(Action::Play(id, Some(Minion(a)))).unwrap();
        let returned = w.players[0].hand[0];
        assert_ne!(returned.id, id);
        assert_eq!(returned.card.spell_damage, 5);
        w.deal(Us, Minion(b), Damage(2), Tags::empty());
        w.apply(Action::Play(returned.id, Some(Minion(b)))).unwrap();
        assert!(w[Them].board.is_empty());
        assert!(w.players[0].hand.is_empty());
        assert!(w.gaps.is_empty());
    });
}

#[test]
fn survival_and_death_choose_different_spell_outcomes() {
    scenario(|w| {
        let target = body(w, Them, 1, 3, Tags::empty());
        w.players[0].deck = vec![card(w, "TEST_ANIMAL"); 2];
        let hit = hold(w, "CORE_EX1_391");
        w.apply(Action::Play(hit, Some(Minion(target)))).unwrap();
        assert_eq!(w[Them].unit(target).unwrap().hp, Health(1));
        assert_eq!(w.players[0].deck.len(), 1);
        let hit = hold(w, "END_020");
        w.apply(Action::Play(hit, Some(Minion(target)))).unwrap();
        assert!(w[Them].board.is_empty());
        assert_eq!(w[Us].board.len(), 1);
        assert_eq!(w[Us].board[0].card.cost, Mana(1));
        assert_eq!(w.players[0].deck.len(), 1);
        assert!(w.gaps.is_empty());
    });
}

#[test]
fn conditional_draw_checks_the_current_hand_and_filters_by_kind() {
    scenario(|w| {
        w.players[0].deck = vec![card(w, "TEST_ANIMAL"), card(w, "TIME_715")];
        for expected in [2, 1] {
            if expected == 1 {
                let mut large = card(w, "TEST_ANIMAL");
                large.cost = Mana(5);
                w.receive(Us, large);
            }
            let hit = hold(w, "TIME_750");
            w.apply(Action::Play(hit, Some(Hero(Them)))).unwrap();
            assert_eq!(w.players[0].deck.len(), expected);
        }
        assert_eq!(w.players[0].deck[0].def, card(w, "TIME_715").def);
        assert_eq!(w[Them].hp, Health(24));
        assert!(w.gaps.is_empty());
    });
}

#[test]
fn hero_trigger_precedes_revival_and_preserves_rush() {
    scenario(|w| {
        w[Them].hp = Health(1);
        w[Them].husk = true;
        w[Them].corpses = Corpses(11);
        let defender = body(w, Them, 1, 1, Tags::empty());
        let id = w.summon(Us, card(w, "CS3_020")).unwrap();
        w.trace = Some(vec![]);
        w.apply(Action::Power).unwrap();
        w.apply(Action::Attack(Hero(Us), Hero(Them))).unwrap();
        let log = w.trace.as_ref().unwrap();
        assert!(matches!(
            &log[1..],
            [
                Event::Strike { forced: false, .. },
                Event::Hit {
                    remaining: Health(0),
                    ..
                },
                Event::Strike {
                    forced: true,
                    attack: Attack(16),
                    ..
                },
                Event::Hit {
                    remaining: Health(-16),
                    ..
                },
                Event::Revive {
                    spent: Corpses(11),
                    ..
                }
            ]
        ));
        assert_eq!(w[Them].hp, Health(11));
        assert_eq!(w[Them].corpses, Corpses(0));
        assert!(!w[Them].husk);
        assert!(w.apply(Action::Attack(Minion(id), Hero(Them))).is_err());
        w.apply(Action::Attack(Minion(id), Minion(defender)))
            .unwrap();
        assert!(w[Them].board.is_empty());
        assert_eq!(w[Us].unit(id).unwrap().hp, Health(5));
        assert_eq!(w[Them].hp, Health(11));
    })
}

#[test]
fn hero_trigger_can_kill_without_a_revive() {
    scenario(|w| {
        w[Them].hp = Health(11);
        w.summon(Us, card(w, "CS3_020"));
        w.apply(Action::Power).unwrap();
        w.apply(Action::Attack(Hero(Us), Hero(Them))).unwrap();
        assert_eq!(w[Them].hp, Health(-6));
        assert_eq!(w.outcome, Outcome::Win);
        assert!(w.apply(Action::End).is_err());
    })
}

#[test]
fn lethal_spends_twenty_corpses_at_most_once() {
    scenario(|w| {
        w[Us].corpses = Corpses(27);
        play(w, "TIME_618");
        for _ in 0..2 {
            w.deal(Them, Hero(Us), Damage(50), Tags::empty());
            w.settle(Them);
            assert_eq!(w[Us].corpses, Corpses(7));
        }
        assert_eq!(w.outcome, Outcome::Loss);
    })
}

#[test]
fn replacement_destroys_shields_and_reborn_gets_a_new_identity() {
    scenario(|w| {
        let old = body(w, Us, 1, 7, Tags::DIVINE_SHIELD | Tags::REBORN);
        for _ in 1..BOARD {
            body(w, Us, 1, 1, Tags::empty());
        }
        body(w, Them, 1, 1, Tags::DIVINE_SHIELD);
        play(w, "TLC_EVENT_402");
        play(w, "TEST_W");
        assert_eq!((w[Us].board.len(), w[Them].board.len()), (1, 0));
        let next = w[Us].board[0];
        assert_ne!(old, next.id);
        assert_eq!(next.hp, Health(1));
        assert!(!next.has(Tags::REBORN));
        assert_eq!(w[Us].corpses, Corpses(7));
        assert_eq!(w[Us].weapon.unwrap().attack, Attack(2));
        assert_eq!(w.deaths, 8);
    })
}

#[test]
fn linked_copy_is_discarded_only_while_in_hand() {
    for play_copy in [false, true] {
        scenario(|w| {
            let other = hold(w, "CATA_130");
            w.players[0].deck.push(card(w, "CATA_130"));
            play(w, "TLC_603");
            let linked = w[Us].board[0].linked.unwrap();
            assert_ne!(linked, other);
            if play_copy {
                w.apply(Action::Play(linked, None)).unwrap();
            }
            w[Us].board[0].hp = Health(0);
            w.settle(Us);
            assert_eq!(w.players[0].hand.len(), 1);
            assert_eq!(w.players[0].hand[0].id, other);
            assert_eq!(w[Us].board.len(), usize::from(play_copy));
        })
    }
}

#[test]
fn payment_before_summon_charges_only_the_old_copy() {
    scenario(|w| {
        w[Us].mana = Mana(1);
        play(w, "CATA_130");
        assert_eq!(w[Us].board[0].hp, Health(1));
        let early = hold(w, "TIME_702");
        w.players[0].deck.push(card(w, "TIME_702"));
        w[Us].mana = Mana(1);
        play(w, "TLC_603");
        assert_eq!(w[Us].board[0].hp, Health(2));
        assert!(w.players[0].hand[0].card.charged);
        assert!(!w.players[0].hand[1].card.charged);
        w[Us].mana = Mana(1);
        w.apply(Action::Play(early, Some(Hero(Them)))).unwrap();
        assert_eq!((w[Us].armor, w[Them].hp), (Armor(5), Health(27)));
    })
}

#[test]
fn attack_legality_is_atomic_and_shields_block_poison_and_lifesteal() {
    scenario(|w| {
        w[Us].hp = Health(10);
        let a = body(
            w,
            Us,
            3,
            6,
            Tags::CHARGE | Tags::POISONOUS | Tags::LIFESTEAL | Tags::WINDFURY,
        );
        let b = body(w, Them, 1, 10, Tags::TAUNT | Tags::DIVINE_SHIELD);
        let mut old = w.clone();
        assert!(w.apply(Action::Attack(Minion(a), Hero(Them))).is_err());
        assert_eq!(old.rng.next_u64(), w.rng.next_u64());
        assert_eq!(old[Us].board, w[Us].board);
        w.apply(Action::Attack(Minion(a), Minion(b))).unwrap();
        assert_eq!(w[Us].hp, Health(10));
        assert_eq!(w[Them].board[0].hp, Health(10));
        w.apply(Action::Attack(Minion(a), Minion(b))).unwrap();
        assert_eq!(w[Us].hp, Health(13));
        assert_eq!(w[Us].board[0].hp, Health(4));
        assert!(w[Them].board.is_empty());
        assert!(w.apply(Action::Attack(Minion(a), Hero(Them))).is_err());
    })
}

#[test]
fn split_only_after_surviving_an_attack() {
    for attack in [1, 2] {
        scenario(|w| {
            let target = body(w, Them, attack, 1, Tags::empty());
            play(w, "FIR_953");
            assert_eq!(w[Them].hp, Health(30));
            w.apply(Action::Attack(Minion(w[Us].board[0].id), Minion(target)))
                .unwrap();
            assert_eq!(w[Them].hp, Health(if attack == 1 { 23 } else { 30 }));
        })
    }
}

#[test]
fn steal_ignores_armor_stealth_and_shield() {
    scenario(|w| {
        w[Them].armor = Armor(8);
        body(w, Them, 2, 3, Tags::DIVINE_SHIELD | Tags::STEALTH);
        w[Us].blood = 4;
        play(w, "BE_287");
        assert_eq!(w[Them].hp, Health(23));
        assert_eq!(w[Them].maximum, Health(23));
        assert_eq!(w[Them].armor, Armor(8));
        assert_eq!(w[Us].board[0].hp, Health(11));
        assert_eq!(w.gaps.len(), 1);
    })
}

#[test]
fn distinct_resource_types_and_last_health() {
    scenario(|w| {
        w[Us].mana = Mana(0);
        w[Us].corpses = Corpses(4);
        w[Us].armor = Armor(2);
        w[Us].hp = Health(2);
        play(w, "TLC_436");
        play(w, "TEST_ARMOR");
        let blood = hold(w, "TEST_BLOOD");
        assert!(w.apply(Action::Play(blood, None)).is_err());
        assert_eq!(w[Us].hp, Health(2));
        w[Us].hp = Health(3);
        w.apply(Action::Play(blood, None)).unwrap();
        assert_eq!(
            (w[Us].hp, w[Us].armor, w[Us].corpses),
            (Health(1), Armor(0), Corpses(0))
        );
    })
}

#[test]
fn forced_summons_skip_battlecries_and_draw_filters_preserve_order() {
    scenario(|w| {
        w.receive(Them, card(w, "TIME_618"));
        play(w, "CORE_CFM_790");
        assert_eq!(w[Them].board.len(), 1);
        assert!(!w[Them].husk);
        w.players[0].deck = vec![card(w, "TEST_ANIMAL"), card(w, "TIME_702")];
        play(w, "BE_208");
        assert_eq!(w.players[0].hand[0].card.attack, Attack(3));
        assert_eq!(w.players[0].deck[0].def, card(w, "TIME_702").def);
        play(w, "BE_EVENT_100");
        assert!(w[Us].minions_only);
        let id = hold(w, "TIME_702");
        assert!(w.apply(Action::Play(id, Some(Hero(Them)))).is_err());
    })
}

#[test]
fn delayed_profile_runs_once_and_fatigue_is_incremental() {
    scenario(|w| {
        play(w, "TEST_TIME");
        assert_eq!(w[Us].armor, Armor(0));
        w.begin();
        assert_eq!((w[Us].armor, w[Them].hp), (Armor(3), Health(28)));
        w.begin();
        assert_eq!((w[Us].armor, w[Them].hp), (Armor(1), Health(28)));
    })
}

fn next_turn(w: &mut World<'_>) {
    w.apply(Action::End).unwrap();
    w.begin();
}

#[test]
fn resistance_lasts_two_enemy_turns_and_enables_the_board_clear() {
    scenario(|w| {
        w[Us].class = Class::Paladin;
        w[Them].class = Class::Druid;
        w.players[0].deck = vec![card(w, "TEST_ANIMAL"); 2];
        w.players[1].deck = vec![
            card(w, "TEST_ANIMAL"),
            card(w, "BE_855"),
            card(w, "TLC_603"),
        ];
        play(w, "TTN_851");
        next_turn(w);
        assert_eq!(w.view().cost(card(w, "TIME_702")), Cost::Mana(Mana(2)));
        let body_id = w.players[1].hand[0].id;
        w.apply(Action::Play(body_id, None)).unwrap();
        assert_eq!(w.players[1].hand.len(), 1);
        body(w, Them, 2, 2, Tags::empty());
        next_turn(w);
        assert_eq!((w[Us].aura, w[Them].tax), (1, 1));
        play(w, "TIME_019");
        assert_eq!(w[Them].hp, Health(27));
        assert!(w[Them].board.is_empty() && w.players[1].hand.is_empty());
        next_turn(w);
        assert_eq!(w.view().cost(card(w, "TIME_702")), Cost::Mana(Mana(2)));
        next_turn(w);
        assert_eq!((w[Us].aura, w[Them].tax), (0, 0));
        play(w, "TIME_019");
        assert_eq!(w[Them].hp, Health(27));
        assert!(w.gaps.is_empty());
    });
}

#[test]
fn pull_one_of_each_aura_and_preserve_the_longest_duration() {
    scenario(|w| {
        w[Us].crystals = Mana(3);
        w.players[0].deck = vec![
            card(w, "END_011"),
            card(w, "TTN_851"),
            card(w, "END_011"),
            card(w, "TEST_ANIMAL"),
            card(w, "TEST_ANIMAL"),
        ];
        w.players[1].deck = vec![card(w, "TEST_ANIMAL"); 3];
        play(w, "TIME_009");
        assert_eq!(w.players[0].deck.len(), 3);
        assert_eq!((w[Us].aura, w[Them].tax), (3, 2));
        next_turn(w);
        next_turn(w);
        assert_eq!(w[Us].mana, Mana(5));
        next_turn(w);
        next_turn(w);
        assert_eq!((w[Us].aura, w[Them].tax), (1, 0));
        play(w, "TIME_019");
        assert_eq!(w[Them].hp, Health(27));
        next_turn(w);
        next_turn(w);
        assert_eq!(w[Us].aura, 0);
        play(w, "TIME_019");
        assert_eq!(w[Them].hp, Health(27));
    });
}

#[test]
fn wrong_input_type_and_unknown_summoned_deathrattle_report_omissions() {
    scenario(|w| {
        play(w, "CORE_ULD_271");
        let rattle = card(w, "TEST_RATTLE");
        let id = w.summon(Them, rattle).unwrap();
        assert_eq!(
            w.gaps,
            vec![(card(w, "CORE_ULD_271").def, Fidelity::Omitted)]
        );
        w.deal(Us, Minion(id), Damage(2), Tags::empty());
        w.settle(Us);
        assert!(w.gaps.contains(&(rattle.def, Fidelity::Omitted)));
    });
}

#[test]
fn power_trigger_works_for_played_and_summoned_bodies() {
    scenario(|w| {
        w[Us].crystals = Mana(5);
        play(w, "JAIL_507");
        play(w, "EDR_470");
        assert_eq!(w[Us].board.len(), 3);
        assert!(w[Us].board.iter().all(|u| u.hp == Health(1)));
        w.apply(Action::Power).unwrap();
        assert_eq!(w[Us].board[0].hp, Health(1));
        assert!(w[Us].board[1..].iter().all(|u| u.hp == Health(3)));
        assert!(w.gaps.is_empty());
    });
}

#[test]
fn every_card_named_in_the_rules_is_listed_as_scripted() {
    let rules = [
        include_str!("effects.rs"),
        include_str!("combat.rs"),
        include_str!("mod.rs"),
        include_str!("../view.rs"),
        include_str!("../state.rs"),
    ];
    for text in rules
        .iter()
        .flat_map(|source| source.split('"').skip(1).step_by(2))
    {
        let id = text.contains('_')
            && text.starts_with(|c: char| c.is_ascii_uppercase())
            && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        assert!(!id || SCRIPTED.contains(&text), "{text}");
    }
}
