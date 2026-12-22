//! What a person needs to play one turn by hand: a board to start from, and
//! the legal moves after the steps taken so far.
use crate::{
    Study,
    catalog::{Catalog, Class, Kind, Tags},
    engine::World,
    opening::{self, Keep},
    plans,
    policy::Style,
    report,
    request::{Request, default_seed},
    state::*,
    view::View,
};
use Side::{Them, Us};
use anyhow::{Context, Result, ensure};
use rand::{Rng, SeedableRng, rngs::StdRng, seq::IndexedRandom};
use serde::Deserialize;
use serde_json::{Value, json};

/// Play the steps of one line on the first sampled deal. Actors and targets are
/// named with the tokens a line uses. Cards drawn on the way stay face down,
/// since every deal draws different ones.
pub(crate) fn explore(study: &Study, q: &Request) -> Result<Value> {
    let position = q.position(study)?;
    let root = position.base.view();
    let mut w = position.deal(q.seed)?;
    let mut played = vec![];
    let line = q.lines.iter().flatten().next();
    if let Some(line) = line {
        let mut plan =
            plans::parse(root, line).with_context(|| format!("Invalid line {line:?}"))?;
        plan.lenient = q.lenient;
        played = plans::steps(&mut w, &plan)?;
    }
    let v = w.view();
    let open = w.outcome == Outcome::Open;
    let foes: Vec<_> = std::iter::once(("0".to_owned(), v.face()))
        .chain(
            (root.enemy.board.iter().enumerate())
                .map(|(i, u)| ((i + 1).to_string(), Character::Minion(u.id))),
        )
        .collect();
    let targets = |legal: &dyn Fn(Character) -> bool| -> Vec<&str> {
        foes.iter()
            .filter(|(_, c)| open && legal(*c))
            .map(|(token, _)| token.as_str())
            .collect()
    };
    let slot = |id: HandId| root.hand.iter().position(|h| h.id == id).map(|i| i + 1);
    let mut players = w.snapshot();
    for (i, u) in v.me.board.iter().enumerate() {
        let actor = (root.me.board.iter().position(|old| old.id == u.id))
            .map(|i| format!("a{}", i + 1))
            .or_else(|| {
                let (card, _) = played.iter().find(|(_, unit)| *unit == u.id)?;
                slot(*card).map(|i| format!("p{i}"))
            });
        players[0]["board"][i]["targets"] = match actor {
            Some(_) => json!(targets(&|t| v.legal_attack(Character::Minion(u.id), t))),
            None => json!([]),
        };
        players[0]["board"][i]["actor"] = json!(actor);
    }
    for (i, u) in v.enemy.board.iter().enumerate() {
        let known = root.enemy.board.iter().position(|old| old.id == u.id);
        players[1]["board"][i]["actor"] = json!(known.map(|i| (i + 1).to_string()));
    }
    let hand = v.hand.iter().map(|h| match slot(h.id) {
        Some(i) => {
            let legal = |t| v.validate(Action::Play(h.id, t)).is_ok();
            let mut card = held(v, h.card);
            card["actor"] = json!(i.to_string());
            card["plain"] = json!(open && legal(None));
            card["targets"] = json!(targets(&|t| legal(Some(t))));
            card
        }
        None => json!({"drawn":true}),
    });
    Ok(json!({
        "mode":"explore", "players":players, "hand":hand.collect::<Vec<_>>(),
        "hero":targets(&|t| v.legal_attack(v.hero(), t)), "power":open && v.can_power(),
        "power_cost":v.power_cost(), "outcome":w.outcome, "turn":root.me.turn,
        "suggested":plans::propose(root), "warnings":position.warnings,
    }))
}

/// Costs and legality come from the same acting view the policy uses.
pub(crate) fn held(v: View<'_>, c: Card) -> Value {
    let d = &v.cat[c.def];
    json!({"card":d.key,"type":d.kind,"cost":v.cost(c),"playable":v.playable(c),
        "attack":c.attack,"health":c.health,
        "tags":c.tags.iter_names().map(|(name,_)|name).collect::<Vec<_>>()})
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scenario {
    #[serde(rename = "scenario")]
    _scenario: bool,
    vs: Option<Class>,
    family: Option<String>,
    #[serde(default = "default_seed")]
    seed: u64,
    turn: Option<u16>,
}

/// Deal a fresh game, let both sides play up to one of our turns, and write
/// down what we would see there as an ordinary position request. Boards where
/// the choice of move matters are preferred to ones that are already decided.
pub(crate) fn scenario(study: &Study, q: &Scenario) -> Result<Value> {
    ensure!(
        q.turn.is_none_or(|t| (1..=20).contains(&t)),
        "Choose a turn from 1 to 20"
    );
    let lists = study.opponents(q.vs, q.family.as_deref())?;
    let mut rng = StdRng::seed_from_u64(q.seed);
    let mut best: Option<(f64, Value)> = None;
    let mut weighed = 0;
    // Games can end early, or reach a state that a position cannot describe.
    for attempt in 0..200 {
        let list = *lists.choose(&mut rng).unwrap();
        let turn = q.turn.unwrap_or(rng.random_range(3..=8));
        let first = if rng.random() { Us } else { Them };
        let style = [Style::Balanced, Style::Pressure, Style::Control][rng.random_range(0..3)];
        let seed = rng.random();
        let mut w = World::new(&study.cat, &study.pools, [study.hero, list.hero], seed);
        opening::setup(
            &mut w,
            &study.cat.chef,
            &list.cards,
            first,
            seed,
            Keep::Curve,
        )?;
        while w.outcome == Outcome::Open {
            w.begin();
            if w.side == Us && w[Us].turn >= turn {
                break;
            }
            let style = if w.side == Us { Style::Balanced } else { style };
            plans::finish(&mut w, style, false)?;
        }
        if w.outcome != Outcome::Open {
            continue;
        }
        let v = w.view();
        let choices = v.hand.iter().filter(|h| v.playable(h.card)).count()
            + v.me.board.iter().filter(|u| u.ready()).count();
        // An empty table asks nothing. Accept one only when nothing better came.
        if attempt < 100 && (choices < 2 || v.enemy.board.is_empty()) {
            continue;
        }
        let Some(position) = describe(&study.cat, &w, &list.cards)? else {
            continue;
        };
        let request: Request = serde_json::from_value(position.clone())?;
        if request.position(study).is_err() {
            continue;
        }
        let stake = stake(study, &request)?;
        if best.as_ref().is_none_or(|(most, _)| stake > *most) {
            best = Some((stake, position));
        }
        weighed += 1;
        if stake >= 0.2 || weighed == 12 {
            break;
        }
    }
    if let Some((_, position)) = best {
        return Ok(json!({"mode":"scenario","position":position}));
    }
    anyhow::bail!("These decks finish too quickly to deal a position. Try an earlier turn.")
}

/// How much a quick comparison says the first move is worth. Zero when the
/// game is all but won or lost whatever we do.
fn stake(study: &Study, q: &Request) -> Result<f64> {
    let mut quick = q.clone();
    (quick.trials, quick.horizon) = (Some(48), Some(5));
    let report = report::compare(study, &quick)?;
    let mut scores: Vec<_> = (report["rows"].as_array().into_iter().flatten())
        .filter_map(|row| row["score"].as_f64())
        .collect();
    scores.sort_by(f64::total_cmp);
    let Some(top) = scores.last() else {
        return Ok(0.);
    };
    // Doing nothing is always the floor, so compare with a typical move.
    Ok(if (0.2..=0.92).contains(top) {
        top - scores[scores.len() / 2]
    } else {
        0.
    })
}

fn flags(tags: Tags) -> String {
    [
        (Tags::TAUNT, 't'),
        (Tags::DIVINE_SHIELD, 'd'),
        (Tags::LIFESTEAL, 'l'),
        (Tags::POISONOUS, 'p'),
        (Tags::WINDFURY, 'w'),
        (Tags::ELUSIVE, 'e'),
        (Tags::REBORN, 'b'),
        (Tags::STEALTH, 's'),
        (Tags::CHARGE, 'c'),
        (Tags::CANT_ATTACK, 'n'),
    ]
    .into_iter()
    .filter(|(tag, _)| tags.contains(*tag))
    .map(|(_, flag)| flag)
    .collect()
}

/// Remove one copy, and say whether there was one.
fn spend<T: PartialEq>(from: &mut Vec<T>, item: T) -> bool {
    match from.iter().position(|x| *x == item) {
        Some(i) => {
            from.remove(i);
            true
        }
        None => false,
    }
}

fn describe(
    cat: &Catalog,
    w: &World<'_>,
    theirs: &[crate::catalog::CardId],
) -> Result<Option<Value>> {
    let (me, foe) = (&w[Us], &w[Them]);
    // Cards of a starting list that have left its deck.
    let drawn = |s: Side, list: &[_]| -> Result<Vec<_>> {
        let mut cards = opening::composition(cat, list)?;
        for c in &w.players[s as usize].deck {
            spend(&mut cards, c.def);
        }
        Ok(cards)
    };
    let mut ours = drawn(Us, &cat.chef)?;
    let mut hand = vec![];
    for Held { card, .. } in &w.players[0].hand {
        let key = &cat[card.def].key;
        let printed = Card::printed(cat, card.def);
        if card.def == cat.token || card.gift != Gift::None {
            return Ok(None);
        }
        let own = if card.def == cat.coin || spend(&mut ours, card.def) {
            ""
        } else {
            "+"
        };
        hand.push(if *card == printed || cat[card.def].kind != Kind::Minion {
            format!("{own}{key}")
        } else {
            let (a, h, n) = (card.attack.0, card.health.0, card.cost.0);
            format!("{own}{key}@{a}/{h}{}~{n}", flags(card.tags))
        });
    }
    let mut boards = [vec![], vec![]];
    let mut seen = drawn(Them, theirs)?;
    for Held { card, .. } in &w.players[1].hand {
        spend(&mut seen, card.def);
    }
    for s in BOTH {
        for u in &w[s].board {
            if u.dormant > 0 || !matches!(u.card.gift, Gift::None) || u.linked.is_some() {
                return Ok(None);
            }
            let named = u.card.def != cat.token && !u.silent;
            let own = if s == Them || (named && spend(&mut ours, u.card.def)) {
                ""
            } else {
                "+"
            };
            let name = if named {
                format!("{}@", cat[u.card.def].key)
            } else {
                String::new()
            };
            let spent = if s == Us && u.frozen { "x" } else { "" };
            boards[s as usize].push(format!(
                "{own}{name}{}/{}{}{spent}",
                u.card.attack.0,
                u.hp.0,
                flags(u.card.tags)
            ));
        }
    }
    let mut weapon = |s: Side| -> Option<String> {
        let w = w[s].weapon?;
        let own = if s == Them || spend(&mut ours, w.def) {
            ""
        } else {
            "+"
        };
        let name = if w.def == cat.token {
            String::new()
        } else {
            format!("{}@", cat[w.def].key)
        };
        Some(format!("{own}{name}{}/{}", w.attack.0, w.durability))
    };
    let (mine, others) = (weapon(Us), weapon(Them));
    let key = |id: &crate::catalog::CardId| cat[*id].key.clone();
    let coins = (w.players[1].hand.iter())
        .filter(|h| h.card.def == cat.coin)
        .count();
    let [ally, enemy] = boards;
    let mut out = json!({
        "vs":foe.class, "turn":me.turn, "second":foe.turn == me.turn,
        "mana":me.mana, "crystals":me.crystals, "next":(foe.crystals.0 + 1).min(w.cap.0),
        "self":[me.hp.0, me.armor.0], "life":[foe.hp.0, foe.armor.0], "enemyMax":foe.maximum,
        "hand":hand, "mine":ally, "theirs":enemy,
        "n":w.players[1].hand.len() - coins.min(1), "coin":coins > 0,
        "used":ours.iter().map(key).collect::<Vec<_>>(),
        "seen":seen.iter().map(key).collect::<Vec<_>>(),
        "myCorpses":me.corpses, "corpses":foe.corpses, "kindred":me.kindred,
    });
    if let Some(text) = mine {
        out["myWeapon"] = json!(text);
    }
    if let Some(text) = others {
        out["weapon"] = json!(text);
    }
    if w.cap.0 != 10 {
        out["cap"] = json!(w.cap);
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Twelve plain bodies are enough for boards where trades matter.
    fn study() -> Result<Study> {
        let cards: Vec<_> = (0..12)
            .map(|i| {
                let cost = 1 + i % 6;
                json!({"id":format!("BODY_{i}"), "type":"MINION", "cost":cost,
                    "attack":cost, "health":cost + i % 3,
                    "mechanics":if i == 5 { vec!["TAUNT"] } else { vec![] }})
            })
            .collect();
        let deck: Vec<_> = (0..30).map(|i| format!("BODY_{}", i % 12)).collect();
        let archive = json!({"schema":1, "build":7, "cards":cards}).to_string();
        let lists = json!({"us":{"hero":"Hunter","cards":deck},
            "opponents":[{"name":"Mirror","hero":"Warrior","cards":deck}]})
        .to_string();
        Study::from_archive(archive.as_bytes(), lists.as_bytes())
    }

    #[test]
    fn dealt_positions_repeat_and_every_suggestion_can_be_explored() -> Result<()> {
        let study = study()?;
        for seed in 0..12 {
            let q = json!({"scenario":true, "seed":seed});
            let dealt = study.run(q.clone())?;
            assert_eq!(dealt, study.run(q)?);
            let mut position = dealt["position"].clone();
            position["seed"] = json!(seed);
            position["explore"] = json!(true);
            let start = study.run(position.clone())?;
            assert_eq!(start["outcome"], "open");
            assert!(start["players"][1]["hand"].is_number());
            for line in start["suggested"].as_array().context("No suggestions")? {
                position["lines"] = json!([line]);
                let next = study.run(position.clone())?;
                assert_eq!(next["suggested"], start["suggested"]);
            }
        }
        let early = study.run(json!({"scenario":true, "seed":3, "turn":2}))?;
        assert_eq!(early["position"]["turn"], 2);
        assert!(study.run(json!({"scenario":true, "turn":0})).is_err());
        Ok(())
    }

    #[test]
    fn exploring_names_what_can_still_act_and_hides_drawn_cards() -> Result<()> {
        let study = study()?;
        let q = |lines: Value| {
            json!({"vs":"Warrior", "turn":6, "mana":6, "next":6, "n":2, "self":20, "life":20,
                "hand":["BODY_0", "BODY_5"], "mine":["3/3c"], "theirs":["2/2", "1/4t"],
                "seed":5, "explore":true, "lines":lines})
        };
        let start = study.run(q(Value::Null))?;
        // The Taunt minion is the only legal target, and card 2 fits the mana.
        assert_eq!(start["players"][0]["board"][0]["targets"], json!(["2"]));
        assert_eq!(start["hand"][1]["plain"], true);
        let after = study.run(q(json!(["2 end"])))?;
        assert_eq!(after["players"][0]["mana"], 0);
        assert_eq!(after["hand"].as_array().map(Vec::len), Some(1));
        assert_eq!(after["hand"][0]["actor"], "1");
        assert_eq!(after["hand"][0]["plain"], false);
        assert_eq!(after["players"][0]["board"][1]["actor"], "p2");
        assert!(study.run(q(json!(["a1>1 end"]))).is_err());
        Ok(())
    }
}
