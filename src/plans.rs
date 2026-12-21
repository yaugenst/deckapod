//! A saved sequence refers to the slots in the original public position.
//! Only the continuation policy can use a subsequent draw or summon.
use crate::{
    engine::World,
    policy::{Style, choose},
    state::{Action, Character, Outcome},
    view::View,
};
use anyhow::{Context, Result, anyhow, bail, ensure};

#[derive(Debug)]
enum Tail {
    Auto,
    Combat,
    End,
}

#[derive(Debug)]
pub(crate) struct Plan {
    pub label: String,
    steps: Vec<Action>,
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

fn step(view: View<'_>, token: &str) -> Result<(Action, String)> {
    if token == "power" {
        return Ok((Action::Power, "Hero power".into()));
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
    let (from, name) = if actor == "h" {
        (view.hero(), "Hero".into())
    } else if let Some(slot) = actor.strip_prefix('a') {
        let id = original(&view.me.board, slot)?.id;
        (Character::Minion(id), format!("Ally #{slot}"))
    } else {
        let held = original(view.hand, actor)?;
        let name = &view.cat[held.card.def].name;
        return Ok((
            Action::Play(held.id, target),
            format!("{name} (hand #{actor}){suffix}"),
        ));
    };
    let to = target.context("Attacks need a destination, e.g. h>0 or a1>2")?;
    Ok((Action::Attack(from, to), format!("{name}{suffix}")))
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
        let (action, label) = step(view, token)?;
        // A later action can become legal through an earlier one.
        if steps.is_empty() {
            view.validate(action)?;
        }
        steps.push(action);
        labels.push(label);
    }
    Ok(Plan {
        label: labels.join(", "),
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
        offer((i + 1).to_string(), legal(None), &|t| legal(Some(t)));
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

pub(crate) fn play(w: &mut World<'_>, plan: &Plan, style: Style) -> Result<()> {
    for &action in &plan.steps {
        if w.outcome != Outcome::Open {
            return Ok(());
        }
        // Never attach resolver errors that could describe a sampled state.
        w.apply(action)
            .map_err(|_| anyhow!("Sequence became illegal. Shorten it or use auto."))?;
    }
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
