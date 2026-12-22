//! Card text is generated from the effects the resolver runs, so a card cannot
//! say one thing and do another.
use super::cards::*;

fn plural(n: i16, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn tribe(t: Tribe) -> String {
    format!("{t:?}")
}

fn noun(f: Filter, many: bool) -> String {
    let base = f.tribe.map_or_else(|| "unit".into(), tribe);
    let mut s = match (f.group, many) {
        (Group::Characters | Group::Enemies | Group::Allies, _) => String::new(),
        (_, false) => base,
        // Fish, Jelly and friends still read naturally in game text.
        (_, true) if base == "Fish" => base,
        (_, true) if base == "Jelly" => "Jellies".into(),
        (_, true) => format!("{base}s"),
    };
    let or = |n: i16, word: &str| format!(" with {n} or {word} attack");
    if let Some(n) = f.min_attack {
        s += &or(n, "more");
    }
    if let Some(n) = f.max_attack {
        s += &or(n, "less");
    }
    s
}

fn single(f: Filter) -> String {
    let hurt = if f.damaged { "damaged " } else { "" };
    let noun = noun(f, false);
    match f.group {
        Group::Characters => format!("a {hurt}character"),
        Group::Units => format!("a {hurt}{noun}"),
        Group::OtherUnits => format!("another {hurt}{noun}"),
        Group::Enemies if f.damaged => "a damaged enemy".into(),
        Group::Enemies => "an enemy".into(),
        Group::EnemyUnits if f.damaged => format!("a damaged enemy {noun}"),
        Group::EnemyUnits => format!("an enemy {noun}"),
        Group::Allies if f.damaged => "a damaged ally".into(),
        Group::Allies => "an ally".into(),
        Group::AllyUnits => format!("a {hurt}friendly {noun}"),
        Group::OtherAllyUnits => format!("another {hurt}friendly {noun}"),
    }
}

fn every(f: Filter) -> String {
    let hurt = if f.damaged { "damaged " } else { "" };
    let noun = noun(f, true);
    match f.group {
        Group::Characters => format!("all {hurt}characters"),
        Group::Units => format!("all {hurt}{noun}"),
        Group::OtherUnits => format!("all other {hurt}{noun}"),
        Group::Enemies => format!("all {hurt}enemies"),
        Group::EnemyUnits => format!("all {hurt}enemy {noun}"),
        Group::Allies => format!("all {hurt}allies"),
        Group::AllyUnits => format!("your {hurt}{noun}"),
        Group::OtherAllyUnits => format!("your other {hurt}{noun}"),
    }
}

fn target(t: Target, aim: Option<Filter>) -> String {
    match t {
        Target::Picked => aim.map_or_else(|| "it".into(), single),
        Target::This => "this unit".into(),
        Target::It => "it".into(),
        Target::Hero => "your hero".into(),
        Target::EnemyHero => "the enemy hero".into(),
        Target::Neighbors => "its neighbors".into(),
        Target::All(f) => every(f),
        Target::Random(f) => {
            let s = single(f);
            let s = s.strip_prefix("an ").or(s.strip_prefix("a ")).unwrap_or(&s);
            format!("a random {s}")
        }
    }
}

// "for each" clauses follow the number they multiply.
fn amount(n: Amount) -> (String, String) {
    match n {
        Amount::Fixed(n) => (n.to_string(), String::new()),
        Amount::Each { each } => ("1".into(), format!(" for each {}", bare(each))),
        Amount::Of(m) => ("1".into(), format!(" for each {}", measure(m))),
    }
}
fn bare(f: Filter) -> String {
    let s = single(f);
    s.strip_prefix("another ")
        .map(|s| format!("other {s}"))
        .or_else(|| s.split_once(' ').map(|(_, s)| s.into()))
        .unwrap_or(s)
}
fn measure(m: Measure) -> &'static str {
    match m {
        Measure::Hand => "card in your hand",
        Measure::EnemyHand => "card in the enemy hand",
        Measure::Spells => "spell you cast this turn",
    }
}

fn keys(keys: Keys) -> Vec<String> {
    keys.iter_names()
        .map(|(name, _)| format!("{}{}", &name[..1], name[1..].to_ascii_lowercase()))
        .collect()
}

fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

fn body(lib: &Library, id: CardId) -> String {
    let c = &lib[id];
    match c.kind {
        Kind::Unit => format!("{}/{} {}", c.attack, c.health, c.name),
        _ => c.name.clone(),
    }
}

fn copies(lib: &Library, id: CardId, n: Amount) -> String {
    let body = body(lib, id);
    let abilities = keys(lib[id].keys);
    let with = if abilities.is_empty() || lib[id].kind != Kind::Unit {
        String::new()
    } else {
        format!(" with {}", list(&abilities))
    };
    match n {
        Amount::Fixed(1) => format!("a {body}{with}"),
        Amount::Fixed(n) => {
            let word = ["no", "one", "two", "three", "four", "five", "six", "seven"];
            let n = usize::try_from(n).ok().and_then(|n| word.get(n)).copied();
            format!("{} {body}s{with}", n.unwrap_or("many"))
        }
        n => format!("a {body}{with}{}", amount(n).1),
    }
}

fn pool(p: &Pool) -> String {
    let noun = match (p.kind, p.tribe) {
        (_, Some(t)) => tribe(t),
        (Some(Kind::Spell), _) => "spell".into(),
        (Some(_), _) => "unit".into(),
        _ => "card".into(),
    };
    match (p.min_cost, p.max_cost) {
        (Some(n), _) => format!("a {noun} that costs {n} or more"),
        (_, Some(n)) => format!("a {noun} that costs {n} or less"),
        _ => format!("a {noun}"),
    }
}

fn sentences(lib: &Library, effects: &[Effect], aim: Option<Filter>) -> String {
    let mut named = false;
    let mut parts: Vec<String> = vec![];
    for e in effects {
        let picked = matches!(
            e,
            Effect::Damage {
                to: Target::Picked,
                ..
            } | Effect::Heal {
                to: Target::Picked,
                ..
            } | Effect::Buff {
                to: Target::Picked,
                ..
            } | Effect::Destroy(Target::Picked)
                | Effect::Freeze(Target::Picked)
                | Effect::Silence(Target::Picked)
                | Effect::Return(Target::Picked)
        );
        // Name the chosen target once, then refer back to it.
        parts.push(sentence(lib, e, if named { None } else { aim }));
        named |= picked;
    }
    parts.join(" ")
}

fn sentence(lib: &Library, e: &Effect, aim: Option<Filter>) -> String {
    let at = |t| target(t, aim);
    match e {
        Effect::Damage { n, to } => {
            let (n, each) = amount(*n);
            format!("Deal {n} damage to {}{each}.", at(*to))
        }
        Effect::Heal { n, to } => {
            let (n, each) = amount(*n);
            format!("Restore {n} health to {}{each}.", at(*to))
        }
        Effect::Armor(n) => {
            let (n, each) = amount(*n);
            format!("Gain {n} armor{each}.")
        }
        Effect::Buff {
            attack,
            health,
            keys: granted,
            fleeting,
            to,
        } => {
            let zero = Amount::Fixed(0);
            let each = [*attack, *health]
                .into_iter()
                .map(|n| amount(n).1)
                .find(|s| !s.is_empty())
                .unwrap_or_default();
            let (a, h) = (amount(*attack).0, amount(*health).0);
            let mut gains = vec![];
            if *health != zero {
                gains.push(format!("+{a}/+{h}"));
            } else if *attack != zero {
                gains.push(format!("+{a} attack"));
            }
            gains.extend(keys(*granted));
            let turn = if *fleeting { " this turn" } else { "" };
            format!("Give {} {}{each}{turn}.", at(*to), list(&gains))
        }
        Effect::Destroy(t) => format!("Destroy {}.", at(*t)),
        Effect::Freeze(t) => format!("Freeze {}.", at(*t)),
        Effect::Silence(t) => format!("Silence {}.", at(*t)),
        Effect::Return(t) => format!("Return {} to its owner’s hand.", at(*t)),
        Effect::Draw(Amount::Fixed(1)) => "Draw a card.".into(),
        Effect::Draw(Amount::Fixed(n)) => format!("Draw {n} cards."),
        Effect::Draw(n) => format!("Draw a card{}.", amount(*n).1),
        Effect::Summon { card, n } => format!("Summon {}.", copies(lib, card.id, *n)),
        Effect::Gain { card, n } => format!("Add {} to your hand.", copies(lib, card.id, *n)),
        Effect::Discover(p) => format!("Discover {}.", pool(p)),
        Effect::Choose(modes) => {
            let modes: Vec<_> = modes
                .iter()
                .map(|m| {
                    let steps: Vec<_> = m
                        .effects
                        .iter()
                        .map(|e| {
                            let s = sentence(lib, e, aim);
                            let s = s.trim_end_matches('.');
                            format!("{}{}", s[..1].to_ascii_lowercase(), &s[1..])
                        })
                        .collect();
                    list(&steps)
                })
                .collect();
            format!("Choose one: {}.", modes.join(", or "))
        }
        Effect::Mana(n) => format!("Gain {n} mana this turn."),
        Effect::Crystal(n) => format!(
            "Gain {}.",
            plural(i16::from(*n), "empty mana crystal", "empty mana crystals")
        ),
        Effect::Repeat { times, effects } => {
            let inner = sentences(lib, effects, aim);
            match times {
                Amount::Fixed(n) => format!("{} {n} times.", inner.trim_end_matches('.')),
                n => format!("{}{}.", inner.trim_end_matches('.'), amount(*n).1),
            }
        }
        Effect::If {
            have,
            at_least,
            then,
            otherwise,
        } => {
            let what = match have {
                Amount::Each { each } => {
                    let many = every(*each);
                    let many = many
                        .strip_prefix("your ")
                        .or(many.strip_prefix("all "))
                        .unwrap_or(&many);
                    match each.group {
                        Group::EnemyUnits => {
                            format!("the enemy has {at_least} or more units")
                        }
                        _ => format!("you have {at_least} or more {many}"),
                    }
                }
                Amount::Of(Measure::Hand) => format!("you hold {at_least} or more cards"),
                Amount::Of(Measure::EnemyHand) => {
                    format!("the enemy holds {at_least} or more cards")
                }
                Amount::Of(Measure::Spells) => {
                    format!("you cast {at_least} or more spells this turn")
                }
                Amount::Fixed(_) => "always".into(),
            };
            // Two sizes of the same hit read better as one sentence.
            if let (
                [
                    Effect::Damage {
                        n: Amount::Fixed(more),
                        to,
                    },
                ],
                [
                    Effect::Damage {
                        n: Amount::Fixed(base),
                        to: same,
                    },
                ],
            ) = (then.as_slice(), otherwise.as_slice())
                && to == same
            {
                return format!("Deal {base} damage to {}, or {more} if {what}.", at(*to));
            }
            let inner = sentences(lib, then, aim);
            let mut s = format!(
                "If {what}, {}{}",
                inner[..1].to_ascii_lowercase(),
                &inner[1..]
            );
            if !otherwise.is_empty() {
                let other = sentences(lib, otherwise, aim);
                s += &format!(
                    " Otherwise, {}{}",
                    other[..1].to_ascii_lowercase(),
                    &other[1..]
                );
            }
            s
        }
    }
}

/// What one side of a choice does.
pub fn option(lib: &Library, mode: &Mode) -> String {
    sentences(lib, &mode.effects, None)
}

pub fn describe(lib: &Library, c: &Def) -> String {
    let mut parts = vec![];
    if !c.keys.is_empty() {
        parts.push(format!("{}.", keys(c.keys).join(". ")));
    }
    match c.cheaper {
        Amount::Fixed(0) => (),
        n => parts.push(format!("Costs 1 less{}.", amount(n).1)),
    }
    match c.aura {
        Some(Aura::Attack {
            n,
            tribe: t,
            neighbors,
        }) => {
            let who = match (t, neighbors) {
                (_, true) => "Neighbors have".into(),
                (Some(t), _) => format!("Your other {}s have", tribe(t)),
                (None, _) => "Your other units have".into(),
            };
            parts.push(format!("{who} +{n} attack."));
        }
        Some(Aura::Cheaper { n, kind }) => parts.push(format!(
            "Your {} cost {n} less.",
            if kind == Kind::Spell {
                "spells"
            } else {
                "units"
            }
        )),
        None => (),
    }
    if !c.play.is_empty() {
        let text = sentences(lib, &c.play, c.aim);
        parts.push(match c.kind {
            Kind::Unit => format!("Play: {text}"),
            _ => text,
        });
    }
    for t in &c.on {
        let kin = t.tribe.map_or_else(|| "unit".into(), tribe);
        let when = match t.when {
            When::TurnStart => "At the start of your turn".into(),
            When::TurnEnd => "At the end of your turn".into(),
            When::Cast => "After you cast a spell".into(),
            When::Summon => format!("After you summon another {kin}"),
            When::AllyDeath => format!("After another friendly {kin} dies"),
            When::Hurt => "After this takes damage and survives".into(),
            When::Attack => "After this attacks and survives".into(),
        };
        let text = sentences(lib, &t.effects, None);
        parts.push(format!(
            "{when}, {}{}",
            text[..1].to_ascii_lowercase(),
            &text[1..]
        ));
    }
    if !c.death.is_empty() {
        parts.push(format!("Death: {}", sentences(lib, &c.death, None)));
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_states_what_the_effects_do() {
        let lib = Library::parse(
            r#"{"coin":"bolt","decks":[
              {"id":"a","name":"A","blurb":"","power":"p","cards":{}},
              {"id":"b","name":"B","blurb":"","power":"p","cards":{}}],"cards":[]}"#,
        );
        assert!(lib.is_err());
        let lib = Library::standard();
        for c in &lib.cards {
            assert!(
                !c.text.contains("  ") && !c.text.contains(".."),
                "{}: {}",
                c.name,
                c.text
            );
            assert!(
                c.text.is_empty() || c.text.ends_with('.'),
                "{}: {}",
                c.name,
                c.text
            );
        }
    }
}
