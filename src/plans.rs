//! A saved sequence refers to the slots in the original public position.
//! Only the continuation policy can use a subsequent draw or summon.
use crate::{
    catalog::Kind,
    engine::World,
    policy::{Style, choose},
    state::{Action, Character, HandId, Outcome, UnitId},
    view::View,
};
use anyhow::{Context, Result, anyhow, bail, ensure};

#[derive(Debug)]
enum Tail {
    Auto,
    Combat,
    End,
}

#[derive(Clone, Copy, Debug)]
enum Step {
    Act(Action),
    /// An attack by the minion played from this hand card earlier in the line.
    Follow(HandId, Character),
}

#[derive(Debug)]
pub(crate) struct Plan {
    pub label: String,
    /// Skip a step that a deal made impossible instead of failing.
    pub lenient: bool,
    steps: Vec<Step>,
    tail: Tail,
}

fn original<'a, T>(items: &'a [T], slot: &str) -> Result<&'a T> {
    let index = match slot.as_bytes() {
        [n @ b'1'..=b'9'] => usize::from(n - b'1'),
        b"10" => 9,
        _ => bail!("Expected a one-based slot, got {slot:?}"),
    };
    items
        .get(index)
        .with_context(|| format!("Original slot {slot} is absent"))
}

fn step(view: View<'_>, earlier: &[Step], token: &str) -> Result<(Step, String)> {
    if token == "power" {
        return Ok((Step::Act(Action::Power), "Hero power".into()));
    }
    let (actor, target, suffix) = match token.split_once('>') {
        None => (token, None, String::new()),
        Some((actor, "0")) => (actor, Some(view.face()), " → face".into()),
        Some((actor, dst)) => {
            let id = original(&view.enemy.board, dst)?.id;
            (
                actor,
                Some(Character::Minion(id)),
                format!(" → enemy #{dst}"),
            )
        }
    };
    if let Some(slot) = actor.strip_prefix('p').filter(|_| target.is_some()) {
        let held = original(view.hand, slot)?;
        let def = &view.cat[held.card.def];
        ensure!(
            def.kind == Kind::Minion
                && earlier
                    .iter()
                    .any(|s| matches!(s, Step::Act(Action::Play(id, _)) if *id == held.id)),
            "Play hand card #{slot} before attacking with it"
        );
        return Ok((
            Step::Follow(held.id, target.unwrap()),
            format!("{} (from hand #{slot}){suffix}", def.name),
        ));
    }
    let (from, name) = if actor == "h" {
        (view.hero(), "Hero".into())
    } else if let Some(slot) = actor.strip_prefix('a') {
        let id = original(&view.me.board, slot)?.id;
        (Character::Minion(id), format!("Ally #{slot}"))
    } else {
        let held = original(view.hand, actor)?;
        let name = &view.cat[held.card.def].name;
        return Ok((
            Step::Act(Action::Play(held.id, target)),
            format!("{name} (hand #{actor}){suffix}"),
        ));
    };
    let to = target.context("Attacks need a destination, e.g. h>0 or a1>2")?;
    Ok((
        Step::Act(Action::Attack(from, to)),
        format!("{name}{suffix}"),
    ))
}

pub(crate) fn parse(view: View<'_>, line: &str) -> Result<Plan> {
    let mut tokens = line.split_whitespace().peekable();
    ensure!(tokens.peek().is_some(), "Empty sequence");
    let mut steps = vec![];
    let mut labels = vec![];
    let mut tail = Tail::Auto;
    while let Some(token) = tokens.next() {
        let marker = match token {
            "end" => Some((Tail::End, "end turn")),
            "combat" => Some((Tail::Combat, "attacks only")),
            "auto" => Some((Tail::Auto, "automatic play")),
            _ => None,
        };
        if let Some((continuation, label)) = marker {
            ensure!(tokens.peek().is_none(), "{token} must come last");
            tail = continuation;
            labels.push(label.into());
            break;
        }
        let (next, label) = step(view, &steps, token)?;
        // A later action can become legal through an earlier one.
        if let (true, Step::Act(action)) = (steps.is_empty(), next) {
            view.validate(action)?;
        }
        steps.push(next);
        labels.push(label);
    }
    Ok(Plan {
        label: labels.join(", "),
        lenient: false,
        steps,
        tail,
    })
}

/// Keep one option per visible actor before adding alternative targets.
pub(crate) fn propose(view: View<'_>) -> Vec<String> {
    let mut lines = vec!["combat".into(), "auto".into(), "end".into()];
    if view.can_power() {
        lines.push("power".into());
    }
    let mut alternatives = vec![];
    let mut offer = |actor: String, plain: bool, legal: &dyn Fn(Character) -> bool| {
        let before = lines.len();
        if plain {
            lines.push(actor.clone());
        } else if legal(view.face()) {
            lines.push(format!("{actor}>0"));
        }
        if let Some((i, _)) = view
            .enemy
            .board
            .iter()
            .enumerate()
            .filter(|(_, u)| legal(Character::Minion(u.id)))
            .max_by_key(|(_, u)| u.threat())
        {
            let dst = if lines.len() == before {
                &mut lines
            } else {
                &mut alternatives
            };
            dst.push(format!("{actor}>{}", i + 1));
        }
    };
    offer("h".into(), false, &|t| view.legal_attack(view.hero(), t));
    // Linked copies have different consequences even with identical stats.
    let linked = |id| view.me.board.iter().any(|u| u.linked == Some(id));
    for (i, h) in view.hand.iter().enumerate() {
        if !linked(h.id)
            && view.hand[..i]
                .iter()
                .any(|other| other.card == h.card && !linked(other.id))
        {
            continue;
        }
        let legal = |target| view.validate(Action::Play(h.id, target)).is_ok();
        // Name the target of an aimed card wherever there is one to name.
        let aimed = view.cat[h.card.def].profile.aim.is_some()
            && (view.enemy.board.iter().map(|u| Character::Minion(u.id)))
                .chain([view.face()])
                .any(|t| legal(Some(t)));
        offer((i + 1).to_string(), legal(None) && !aimed, &|t| {
            legal(Some(t))
        });
    }
    for (i, u) in view.me.board.iter().enumerate() {
        offer(format!("a{}", i + 1), false, &|t| {
            view.legal_attack(Character::Minion(u.id), t)
        });
    }
    lines.extend(alternatives);
    lines.truncate(16);
    lines
}

/// Take the written steps and return the units that were played on the way.
pub(crate) fn steps(w: &mut World<'_>, plan: &Plan) -> Result<Vec<(HandId, UnitId)>> {
    let mut played = vec![];
    for &step in &plan.steps {
        if w.outcome != Outcome::Open {
            break;
        }
        let action = match step {
            Step::Act(action) => Some(action),
            Step::Follow(card, to) => played
                .iter()
                .find(|(id, _)| *id == card)
                .map(|&(_, unit)| Action::Attack(Character::Minion(unit), to)),
        };
        let before: Vec<_> = w[w.side].board.iter().map(|u| u.id).collect();
        let card = match action {
            Some(Action::Play(id, _)) => w.view().hand.iter().find(|h| h.id == id).copied(),
            _ => None,
        };
        // Never attach resolver errors that could describe a sampled state.
        let legal = action.is_some_and(|action| w.apply(action).is_ok());
        ensure!(
            legal || plan.lenient,
            "Sequence became illegal. Shorten it or use auto."
        );
        // A played minion takes the first new identity, ahead of any copies.
        if let (true, Some(card)) = (legal, card)
            && let Some(unit) = w[w.side]
                .board
                .iter()
                .filter(|u| u.card.def == card.card.def && !before.contains(&u.id))
                .min_by_key(|u| u.id.0)
        {
            played.push((card.id, unit.id));
        }
    }
    Ok(played)
}

pub(crate) fn play(w: &mut World<'_>, plan: &Plan, style: Style) -> Result<()> {
    steps(w, plan)?;
    if w.outcome != Outcome::Open {
        return Ok(());
    }
    match plan.tail {
        Tail::End => w.apply(Action::End),
        Tail::Combat => finish(w, style, true),
        Tail::Auto => finish(w, style, false),
    }
}

pub(crate) fn finish(w: &mut World<'_>, style: Style, combat_only: bool) -> Result<()> {
    // Fail a looping policy explicitly instead of scoring a truncated turn.
    for _ in 0..128 {
        if w.outcome != Outcome::Open {
            return Ok(());
        }
        let action = choose(w.view(), style, combat_only);
        w.apply(action)
            .map_err(|_| anyhow!("Continuation policy proposed an illegal action"))?;
        if action == Action::End || w.outcome != Outcome::Open {
            return Ok(());
        }
    }
    bail!("Continuation exceeded 128 actions in one turn")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        catalog::{Catalog, Class, Tags},
        engine::Pools,
        state::{
            Attack, Card, Health, Mana,
            Side::{Them, Us},
        },
    };

    fn scenario(run: impl FnOnce(&mut World<'_>) -> Result<()>) -> Result<()> {
        let cards = serde_json::from_str(r#"[{"type":"SPELL","id":"TIME_702","cost":1}]"#)?;
        let cat = Catalog::from_records(cards, vec![], Default::default(), &[])?;
        let pools = Pools::new(&cat);
        let mut w = World::new(&cat, &pools, [Class::Druid, Class::Warrior], 42);
        w[Us].mana = Mana(2);
        run(&mut w)
    }

    #[test]
    fn original_slots_survive_removals_on_both_boards_and_in_hand() -> Result<()> {
        scenario(|w| {
            let body = Card::token(w.cat, 1, 1, Tags::CHARGE);
            for _ in 0..2 {
                w.summon(Us, body);
                w.summon(Them, body);
            }
            w.receive(Us, body);
            let untouched = w.receive(Us, body).unwrap();
            w.receive(Us, Card::token(w.cat, 4, 5, Tags::empty()));
            let plan = parse(w.view(), "a1>1 a2>2 1 3 power h>0 end")?;
            assert!(plan.label.contains("hand #3"));
            play(w, &plan, Style::Balanced)?;
            assert_eq!(w.view().side, Them);
            assert_eq!((w[Them].hp, w[Them].turn), (Health(29), 0));
            assert!(w[Them].board.is_empty());
            assert_eq!(w[Us].board[1].card.attack, Attack(4));
            assert_eq!(w.players[0].hand[0].id, untouched);
            Ok(())
        })
    }

    #[test]
    fn replacements_cannot_be_substituted_for_originals() -> Result<()> {
        scenario(|w| {
            let body = Card::token(w.cat, 2, 5, Tags::CHARGE | Tags::WINDFURY);
            w.summon(Us, body);
            let old = w
                .summon(Them, Card::token(w.cat, 1, 1, Tags::REBORN))
                .unwrap();
            w.receive(Us, body);
            let other = w.receive(Us, body).unwrap();
            let attack = parse(w.view(), "a1>1 a1>1 end")?;
            let repeat = parse(w.view(), "1 1 end")?;
            let mut clone = w.clone();
            let error = play(&mut clone, &repeat, Style::Balanced).unwrap_err();
            assert_eq!(clone.view().hand[0].id, other);
            let second = play(w, &attack, Style::Balanced).unwrap_err();
            assert_ne!(w[Them].board[0].id, old);
            assert_eq!(format!("{error:#}"), format!("{second:#}"));
            Ok(())
        })
    }

    #[test]
    fn menu_and_manual_steps_share_legality() -> Result<()> {
        scenario(|w| {
            w.receive(Us, Card::printed(w.cat, w.cat.resolve("TIME_702")?));
            w.summon(Us, Card::token(w.cat, 2, 5, Tags::CHARGE));
            w.summon(Them, Card::token(w.cat, 9, 9, Tags::STEALTH));
            w.summon(Them, Card::token(w.cat, 1, 3, Tags::TAUNT));
            for line in [
                "",
                "0",
                "01>0",
                "1",
                "1>1",
                "a1>0",
                "a1>1",
                "a1",
                "power>0",
                "power 2",
                "power a2>0",
                "power h>>1",
                "combat end",
                "auto 1",
                "end end",
            ] {
                assert!(parse(w.view(), line).is_err(), "{line}");
            }
            let lines = propose(w.view());
            for expected in ["combat", "auto", "end", "power", "1>0", "1>2", "a1>2"] {
                assert!(lines.iter().any(|s| s == expected), "{lines:?}");
            }
            for line in lines {
                let plan = parse(w.view(), &line)?;
                let mut copy = w.clone();
                play(&mut copy, &plan, Style::Balanced)?;
                assert_eq!(copy.side, Them);
                if line == "combat" {
                    assert_eq!(copy.players[0].hand, w.players[0].hand);
                    assert!(!copy[Us].powered);
                }
            }
            Ok(())
        })
    }

    #[test]
    fn identical_copies_share_a_suggestion_unless_linked() -> Result<()> {
        scenario(|w| {
            let body = Card::token(w.cat, 1, 1, Tags::empty());
            w.summon(Us, body);
            for _ in 1..10 {
                w.receive(Us, body);
            }
            w[Us].board[0].linked = w.receive(Us, body);
            let lines = propose(w.view());
            assert!(lines.iter().any(|s| s == "1"));
            assert!(lines.iter().any(|s| s == "10"));
            assert!(!lines.iter().any(|s| s == "2"));
            let plan = parse(w.view(), "10 2 end")?;
            play(w, &plan, Style::Balanced)?;
            assert_eq!(w.players[0].hand.len(), 8);
            Ok(())
        })
    }

    #[test]
    fn a_minion_can_attack_after_its_line_plays_it() -> Result<()> {
        scenario(|w| {
            let body = Card::token(w.cat, 3, 3, Tags::CHARGE);
            w.receive(Us, body);
            w.receive(Us, Card::printed(w.cat, w.cat.resolve("TIME_702")?));
            for line in ["p1>0 end", "2>0 p2>0 end", "1 p3>0 end"] {
                assert!(parse(w.view(), line).is_err(), "{line}");
            }
            let mut plan = parse(w.view(), "1 p1>0 p1>0 end")?;
            let error = play(&mut w.clone(), &plan, Style::Balanced).unwrap_err();
            assert!(error.to_string().contains("illegal"));
            plan.lenient = true;
            play(w, &plan, Style::Balanced)?;
            assert_eq!((w[Them].hp, w.side), (Health(27), Them));
            Ok(())
        })
    }

    #[test]
    fn an_aimed_card_names_its_targets_and_hits_the_one_chosen() -> Result<()> {
        let cards = serde_json::from_str(
            r#"[{"type":"SPELL","id":"BOLT","cost":1},{"type":"SPELL","id":"NET","cost":1}]"#,
        )?;
        let profiles = serde_json::from_str(
            r#"{"BOLT":{"grade":"estimate","aim":"any","damage":3},
                "NET":{"grade":"estimate","aim":"minion","freeze":1}}"#,
        )?;
        let cat = Catalog::from_records(cards, vec![], profiles, &[])?;
        let pools = Pools::new(&cat);
        let mut w = World::new(&cat, &pools, [Class::Druid, Class::Warrior], 42);
        w[Us].mana = Mana(2);
        for key in ["BOLT", "NET"] {
            w.receive(Us, Card::printed(&cat, cat.resolve(key)?));
        }
        // Left alone, the engine picks a target by itself.
        let alone = propose(w.view());
        assert!(alone.iter().any(|s| s == "1>0"), "{alone:?}");
        assert!(alone.iter().any(|s| s == "2"), "{alone:?}");
        for (health, tags) in [(3, Tags::empty()), (3, Tags::ELUSIVE), (4, Tags::empty())] {
            w.summon(Them, Card::token(&cat, 2, health, tags));
        }
        let lines = propose(w.view());
        for (line, offered) in [
            ("1", false),
            ("1>0", true),
            ("1>2", false),
            ("1>3", true),
            ("2", false),
            ("2>0", false),
            ("2>3", true),
        ] {
            assert_eq!(lines.iter().any(|s| s == line), offered, "{line} {lines:?}");
        }
        let third = w[Them].board[2].id;
        let plan = parse(w.view(), "1>1 2>3 end")?;
        play(&mut w, &plan, Style::Balanced)?;
        assert_eq!(w[Them].board.len(), 2);
        assert_eq!(w[Them].hp, Health(30));
        let frozen: Vec<_> = w[Them].board.iter().filter(|u| u.frozen).collect();
        assert_eq!(frozen.iter().map(|u| u.id).collect::<Vec<_>>(), [third]);
        Ok(())
    }

    #[test]
    fn lethal_stops_before_a_later_step_or_end() -> Result<()> {
        scenario(|w| {
            w[Them].hp = Health(1);
            let plan = parse(w.view(), "power h>0 power end")?;
            play(w, &plan, Style::Balanced)?;
            assert_eq!(w.outcome, Outcome::Win);
            assert_eq!(w.side, Us);
            Ok(())
        })
    }
}
