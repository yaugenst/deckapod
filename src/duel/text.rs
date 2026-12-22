//! Card text is generated from the effects the resolver runs, so a card cannot
//! say one thing and do another.
use super::cards::*;

fn plural(n: i16, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn title(name: &str) -> String {
    format!("{}{}", &name[..1], name[1..].to_ascii_lowercase())
}

fn lower(s: &str) -> String {
    format!("{}{}", s[..1].to_ascii_lowercase(), &s[1..])
}

fn tribe(t: Tribes) -> String {
    let names: Vec<_> = t.iter_names().map(|(name, _)| title(name)).collect();
    names.join(" or ")
}

fn herd(t: Tribes) -> String {
    match tribe(t).as_str() {
        // Fish, Jelly and friends still read naturally in game text.
        "Fish" => "Fish".into(),
        "Jelly" => "Jellies".into(),
        one => format!("{one}s"),
    }
}

fn noun(f: Filter, many: bool) -> String {
    let mut s = match (f.group, many) {
        (Group::Characters | Group::Others | Group::Enemies | Group::Allies | Group::Heroes, _) => {
            String::new()
        }
        (_, false) if f.tribe.is_empty() => "unit".into(),
        (_, true) if f.tribe.is_empty() => "units".into(),
        (_, false) => tribe(f.tribe),
        (_, true) => herd(f.tribe),
    };
    if !f.keys.is_empty() {
        s += &format!(" with {}", list(&keys(f.keys)));
    }
    let or = |n: i16, word: &str| format!(" with {n} or {word} attack");
    if let Some(n) = f.min_attack {
        s += &or(n, "more");
    }
    if let Some(n) = f.max_attack {
        s += &or(n, "less");
    }
    s
}

fn state(f: Filter) -> &'static str {
    match f {
        Filter { damaged: true, .. } => "damaged ",
        Filter {
            undamaged: true, ..
        } => "undamaged ",
        Filter { frozen: true, .. } => "frozen ",
        _ => "",
    }
}

fn single(f: Filter) -> String {
    let state = state(f);
    let noun = noun(f, false);
    let phrase = match f.group {
        Group::Characters => format!("{state}character"),
        Group::Others | Group::OtherUnits | Group::OtherAllyUnits => {
            let friendly = if f.group == Group::OtherAllyUnits {
                "friendly "
            } else {
                ""
            };
            let noun = if f.group == Group::Others {
                "character"
            } else {
                &noun
            };
            return format!("another {state}{friendly}{noun}");
        }
        Group::Units => format!("{state}{noun}"),
        Group::Enemies => format!("{state}enemy"),
        Group::EnemyUnits => format!("{state}enemy {noun}"),
        Group::Allies => format!("{state}ally"),
        Group::AllyUnits => format!("{state}friendly {noun}"),
        Group::This => return "this unit".into(),
        Group::Heroes => format!("{state}hero"),
    };
    let an = phrase.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']);
    format!(
        "{} {phrase}",
        if an && !phrase.starts_with("unit") {
            "an"
        } else {
            "a"
        }
    )
}

fn every(f: Filter) -> String {
    let state = state(f);
    let noun = noun(f, true);
    let other = if f.rest { "other " } else { "" };
    match f.group {
        Group::Characters => format!("all {other}{state}characters"),
        Group::Others => format!("all other {state}characters"),
        Group::Units => format!("all {other}{state}{noun}"),
        Group::OtherUnits => format!("all other {state}{noun}"),
        Group::Enemies => format!("all {other}{state}enemies"),
        Group::EnemyUnits => format!("all {other}{state}enemy {noun}"),
        Group::Allies => format!("all {other}{state}allies"),
        Group::AllyUnits => format!("your {other}{state}{noun}"),
        Group::OtherAllyUnits => format!("your other {state}{noun}"),
        Group::This => "this unit".into(),
        Group::Heroes => format!("all {state}heroes"),
    }
}

fn without_article(s: &str) -> &str {
    s.strip_prefix("an ").or(s.strip_prefix("a ")).unwrap_or(s)
}

fn target(t: Target, aim: Option<Filter>) -> String {
    match t {
        Target::Picked => aim.map_or_else(|| "it".into(), single),
        Target::This => "this unit".into(),
        Target::It | Target::Newest => "it".into(),
        Target::Hero => "your hero".into(),
        Target::EnemyHero => "the enemy hero".into(),
        Target::Neighbors | Target::Beside => "its neighbors".into(),
        Target::All(f) => every(f),
        Target::Spare(f) => format!("{} except a random one", every(f)),
        Target::Random(f) => {
            let s = single(f);
            match s.strip_prefix("another ") {
                Some(s) => format!("another random {s}"),
                None => format!("a random {}", without_article(&s)),
            }
        }
        Target::Few(n, f) => format!(
            "{n} random {}",
            every(f)
                .trim_start_matches("all ")
                .trim_start_matches("your ")
        ),
    }
}

// "for each" clauses follow the number they multiply.
fn amount(n: Amount) -> (String, String) {
    match n {
        Amount::Fixed(n) => (n.to_string(), String::new()),
        Amount::Each { each, n } => (n.to_string(), format!(" for each {}", bare(each))),
        Amount::Of(m) => ("1".into(), format!(" for each {}", measure(m))),
        Amount::Per { per, n } => (n.to_string(), format!(" for each {}", measure(per))),
        Amount::Picked { picked } => ("1".into(), format!(" if it is {}", single(picked))),
        Amount::Held { held } => (
            "1".into(),
            format!(" for each {} in your hand", tribe(held)),
        ),
        Amount::Between { low, high } => (format!("{low} to {high}"), String::new()),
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
        Measure::OtherHand => "other card in your hand",
        Measure::HandGap => "card the enemy holds more than you",
        Measure::EnemyHand => "card in the enemy hand",
        Measure::Spells => "spell you cast this turn",
        Measure::Played => "other card you played this turn",
        Measure::Armor => "armor you have",
        Measure::Health => "health you have",
        Measure::Missing => "damage your hero has taken",
        Measure::HeroAttack => "attack of your hero",
        Measure::Weapon => "attack of your weapon",
        Measure::Durability => "durability of your weapon",
        Measure::EnemyDurability => "durability of the enemy weapon",
        Measure::Secrets => "secret you have",
        Measure::PickedAttack => "attack it has",
        Measure::PickedHealth => "health it has",
        Measure::PickedDead => "death",
        Measure::NextAttack => "attack of its neighbors",
        Measure::NextHealth => "health of its neighbors",
    }
}

fn keys(keys: Keys) -> Vec<String> {
    keys.iter_names().map(|(name, _)| title(name)).collect()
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
        Kind::Unit | Kind::Weapon => format!("{}/{} {}", c.attack, c.health, c.name),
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

fn kind(k: Option<Kind>) -> &'static str {
    match k {
        Some(Kind::Unit) => "unit",
        Some(Kind::Spell) => "spell",
        Some(Kind::Weapon) => "weapon",
        _ => "card",
    }
}

fn pool(p: &Pool) -> String {
    let noun = match p.kind {
        _ if p.trap => "secret".into(),
        _ if !p.tribe.is_empty() => tribe(p.tribe),
        k => kind(k).to_owned(),
    };
    let whose = match p.from {
        From::Foe => " from the enemy’s class",
        From::Class => " from your class",
        _ => "",
    };
    let mut s = format!("a {noun}{whose}");
    s += &match (p.min_cost, p.max_cost) {
        (Some(a), Some(b)) if a == b => format!(" that costs {a}"),
        (Some(n), _) => format!(" that costs {n} or more"),
        (_, Some(n)) => format!(" that costs {n} or less"),
        _ => String::new(),
    };
    s += &match (p.min_attack, p.max_attack) {
        (Some(n), _) => format!(" with {n} or more attack"),
        (_, Some(n)) => format!(" with {n} or less attack"),
        _ => String::new(),
    };
    s
}

fn picks(e: &Effect) -> bool {
    match e {
        Effect::Damage { to, .. }
        | Effect::Heal { to, .. }
        | Effect::Buff { to, .. }
        | Effect::Set { to, .. }
        | Effect::Swap(to)
        | Effect::Strip { to, .. }
        | Effect::Destroy(to)
        | Effect::Freeze(to)
        | Effect::Silence(to)
        | Effect::Return { to, .. }
        | Effect::Steal { to, .. }
        | Effect::Transform { to, .. }
        | Effect::Mimic(to)
        | Effect::Attach { to, .. }
        | Effect::Copy { of: to, .. } => *to == Target::Picked,
        _ => false,
    }
}

fn sentences(lib: &Library, effects: &[Effect], aim: Option<Filter>) -> String {
    let mut named = false;
    let mut parts: Vec<String> = vec![];
    for e in effects {
        // Name the chosen target once, then refer back to it.
        parts.push(sentence(lib, e, if named { None } else { aim }));
        named |= picks(e);
    }
    parts.join(" ")
}

fn condition(have: Amount, at_least: i16) -> String {
    let some = |what: &str| {
        if at_least == 1 {
            format!("you have a {what}")
        } else {
            format!("you have {at_least} or more {what}s")
        }
    };
    match have {
        Amount::Each { each, .. } => {
            let many = every(each);
            let many = many
                .strip_prefix("your ")
                .or(many.strip_prefix("all "))
                .unwrap_or(&many);
            match each.group {
                Group::EnemyUnits => format!("the enemy has {at_least} or more units"),
                _ => format!("you have {at_least} or more {many}"),
            }
        }
        Amount::Of(m) => match m {
            Measure::Hand => format!("you hold {at_least} or more cards"),
            Measure::EnemyHand => format!("the enemy holds {at_least} or more cards"),
            Measure::Spells => format!("you cast {at_least} or more spells this turn"),
            Measure::Played => "you played another card this turn".into(),
            Measure::Secrets => some("secret"),
            Measure::Weapon | Measure::Durability => "you have a weapon".into(),
            Measure::EnemyDurability => "the enemy has a weapon".into(),
            Measure::PickedDead => "it dies".into(),
            m => format!("there is {at_least} or more {}", measure(m)),
        },
        Amount::Per { per, n } => {
            // Only "at most" is written this way, with a negative factor.
            format!("there is {} or less {}", at_least / n, measure(per))
        }
        Amount::Picked { picked } => format!("it is {}", single(picked)),
        Amount::Held { held } => format!("you hold a {}", tribe(held)),
        Amount::Between { low, high } => {
            let chance = 100 * (high - at_least + 1) / (high - low + 1);
            format!("you are lucky ({chance}%)")
        }
        Amount::Fixed(_) => "always".into(),
    }
}

fn sentence(lib: &Library, e: &Effect, aim: Option<Filter>) -> String {
    let at = |t| target(t, aim);
    match e {
        Effect::Damage { n, to } => {
            let (n, each) = amount(*n);
            format!("Deal {n} damage to {}{each}.", at(*to))
        }
        Effect::Split { n, among } => {
            let (n, each) = amount(*n);
            format!(
                "Deal {n} damage split at random among {}{each}.",
                every(*among)
            )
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
        Effect::Set { attack, health, to } => {
            let part = |n: &Option<Amount>, what: &str| {
                n.map(|n| match n {
                    Amount::Fixed(n) => format!("{what} to {n}"),
                    n => format!("{what} to 1{}", amount(n).1),
                })
            };
            let parts: Vec<_> = [part(attack, "attack"), part(health, "health")]
                .into_iter()
                .flatten()
                .collect();
            format!("Set the {} for {}.", list(&parts), at(*to))
        }
        Effect::Rally(cards) => {
            let names: Vec<_> = cards
                .iter()
                .map(|c| copies(lib, c.id, Amount::Fixed(1)))
                .collect();
            format!("Summon at random {}.", names.join(", or "))
        }
        Effect::Lottery(effects) => {
            let options: Vec<_> = effects
                .iter()
                .map(|e| lower(sentence(lib, e, aim).trim_end_matches('.')))
                .collect();
            format!("At random, {}.", options.join(", or "))
        }
        Effect::Swap(t) => format!("Swap the attack and health of {}.", at(*t)),
        Effect::Strip { keys: lost, to } => {
            format!("Remove {} from {}.", list(&keys(*lost)), at(*to))
        }
        Effect::Destroy(t) => format!("Destroy {}.", at(*t)),
        Effect::Freeze(t) => format!("Freeze {}.", at(*t)),
        Effect::Silence(t) => format!("Silence {}.", at(*t)),
        Effect::Return { to, less } => {
            let mut s = format!("Return {} to its owner’s hand.", at(*to));
            if *less != 0 {
                let word = if *less > 0 { "less" } else { "more" };
                s += &format!(" It costs {} {word}.", less.abs());
            }
            s
        }
        Effect::Steal { to, fleeting } => format!(
            "Take control of {}{}.",
            at(*to),
            if *fleeting { " this turn" } else { "" }
        ),
        Effect::Transform { to, card } => {
            let new = copies(lib, card.id, Amount::Fixed(1));
            format!("Turn {} into {new}.", at(*to))
        }
        Effect::Mimic(t) => format!("Become a copy of {}.", at(*t)),
        Effect::Revive { health } => match health {
            Some(n) => format!("Return it to life with {n} health."),
            None => "Return it to life.".into(),
        },
        Effect::Attach { to, card } => {
            format!("Give {} “{}”", at(*to), describe(lib, &lib[card.id]))
        }
        Effect::Draw(Amount::Fixed(1)) => "Draw a card.".into(),
        Effect::Draw(Amount::Fixed(n)) => format!("Draw {n} cards."),
        Effect::Draw(n) => format!("Draw a card{}.", amount(*n).1),
        Effect::Dig(n) => {
            format!("Look at the top {n} cards of your deck. Draw one and discard the others.")
        }
        Effect::Fetch { what, n, less } => {
            let mut s = match n {
                Amount::Fixed(1) => format!("Draw {} from your deck.", pool(what)),
                n => {
                    let (n, each) = amount(*n);
                    format!("Draw {} from your deck {n} times{each}.", pool(what))
                }
            };
            if *less > 0 {
                s += &format!(" It costs {less} less.");
            }
            s
        }
        Effect::Discard(Amount::Fixed(1)) => "Discard a random card.".into(),
        Effect::Discard(n) => {
            let (n, each) = amount(*n);
            format!("Discard {n} random cards{each}.")
        }
        Effect::Copy { of, hand: false } => format!("Summon a copy of {}.", at(*of)),
        Effect::Copy { of, hand: true } => format!("Add a copy of {} to your hand.", at(*of)),
        Effect::Conjure { what, n, hand } => {
            let what = pool(what).replacen("a ", "a random ", 1);
            let what = match n {
                Amount::Fixed(1) => what,
                n => {
                    let (n, each) = amount(*n);
                    format!("{what}, {n} times{each}")
                }
            };
            if *hand {
                format!("Add {what} to your hand.")
            } else {
                format!("Summon {what}.")
            }
        }
        Effect::Spy { deck, n } => {
            let place = if *deck { "deck" } else { "hand" };
            let (n, each) = amount(*n);
            let what = plural(n.parse().unwrap_or(1), "random card", "random cards");
            format!("Copy {what} from the enemy’s {place} to your hand{each}.")
        }
        Effect::Equip(card) => format!("Equip {}.", copies(lib, card.id, Amount::Fixed(1))),
        Effect::Sharpen { attack, durability } => match (*attack, *durability) {
            (n, Amount::Fixed(0)) => format!("Give your weapon +{} attack.", amount(n).0),
            (Amount::Fixed(0), Amount::Fixed(n)) if n < 0 => {
                format!("Your weapon loses {} durability.", -n)
            }
            (Amount::Fixed(0), n) => format!("Give your weapon +{} durability.", amount(n).0),
            (a, d) => format!("Give your weapon +{}/+{}.", amount(a).0, amount(d).0),
        },
        Effect::Disarm => "Destroy your weapon.".into(),
        Effect::Expose => "Destroy all your secrets.".into(),
        Effect::Promise {
            less,
            kind: k,
            trap,
        } => {
            let what = if *trap { "secret" } else { kind(Some(*k)) };
            format!("Your next {what} this turn costs {less} less.")
        }
        Effect::Inherit(card) => {
            format!("Your power becomes “{}”", describe(lib, &lib[card.id]))
        }
        Effect::Rival(effects) => {
            format!(
                "The enemy does this: {}",
                lower(&sentences(lib, effects, aim))
            )
        }
        Effect::Redirect(t) => format!("The attack hits {} instead.", at(*t)),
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
                            let s = sentence(lib, e, m.aim.or(aim));
                            lower(s.trim_end_matches('.'))
                        })
                        .collect();
                    list(&steps)
                })
                .collect();
            format!("Choose one: {}.", modes.join(", or "))
        }
        Effect::Mana(n) => format!("Gain {n} mana this turn."),
        Effect::Crystal(n) if *n < 0 => {
            let n = i16::from(-n);
            format!("Lose {}.", plural(n, "mana crystal", "mana crystals"))
        }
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
            let what = condition(*have, *at_least);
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
            if then.is_empty() {
                return format!("Unless {what}, {}", lower(&sentences(lib, otherwise, aim)));
            }
            let mut s = format!("If {what}, {}", lower(&sentences(lib, then, aim)));
            if !otherwise.is_empty() {
                s += &format!(" Otherwise, {}", lower(&sentences(lib, otherwise, aim)));
            }
            s
        }
        // Steps of an attack, which no card spells out.
        Effect::Strike | Effect::Spring(_) => String::new(),
    }
}

/// What one side of a choice does.
pub fn option(lib: &Library, mode: &Mode) -> String {
    sentences(lib, &mode.effects, mode.aim)
}

fn aura(a: &Aura) -> String {
    let during = |have: Option<Amount>| {
        have.map_or_else(String::new, |n| format!(" while {}", condition(n, 1)))
    };
    match *a {
        Aura::Bonus {
            attack,
            health,
            keys: granted,
            to,
            have,
        } => {
            let who = match to {
                Target::Neighbors => "Neighbors have".into(),
                Target::This => "This has".into(),
                to => {
                    let who = target(to, None);
                    format!("{}{} have", who[..1].to_ascii_uppercase(), &who[1..])
                }
            };
            let zero = Amount::Fixed(0);
            let mut gains = vec![];
            let ((a, each), (h, _)) = (amount(attack), amount(health));
            if health != zero {
                gains.push(format!("+{a}/+{h}"));
            } else if attack != zero {
                gains.push(format!("+{a} attack"));
            }
            gains.extend(keys(granted));
            format!("{who} {}{each}{}.", list(&gains), during(have))
        }
        Aura::Cheaper {
            n,
            kind: k,
            side,
            floor,
        } => {
            let whose = match side {
                Side::Own => "Your",
                Side::Foe => "Enemy",
                Side::Any => "All",
            };
            let (n, word) = (n.abs(), if n < 0 { "more" } else { "less" });
            let floor = if floor > 0 {
                format!(", but at least {floor}")
            } else {
                String::new()
            };
            format!("{whose} {}s cost {n} {word}{floor}.", kind(k))
        }
        Aura::Spells(n) => format!("Your spells deal {n} more damage."),
        Aura::Weapon { n, have } => format!("Your weapon has +{n} attack{}.", during(have)),
    }
}

fn whenever(t: &Trigger) -> String {
    let one = |base: &str| {
        let what = if t.tribe.is_empty() {
            base.to_owned()
        } else {
            tribe(t.tribe)
        };
        match t.of {
            Some(f) => format!("{what}{}", noun(f, false).trim_start_matches("unit")),
            None => what,
        }
    };
    let (you, your) = match t.side {
        Side::Own => ("you", "your"),
        Side::Foe => ("the enemy", "the enemy’s"),
        Side::Any => ("anyone", "each"),
    };
    let s = if t.side == Side::Own { "" } else { "s" };
    match t.when {
        When::TurnStart => format!("At the start of {your} turn"),
        When::TurnEnd => format!("At the end of {your} turn"),
        When::Casting => format!("Whenever {you} cast{s} a spell"),
        When::Cast => format!("After {you} cast{s} a spell"),
        When::Play => format!("Whenever {you} play{s} a card"),
        When::Overload => format!("Whenever {you} play{s} a card with overload"),
        When::Summoning => format!("Whenever {you} summon{s} another {}", one("unit")),
        When::Summon => format!("After {you} summon{s} another {}", one("unit")),
        When::AllyDeath => match t.side {
            Side::Own => format!("After another friendly {} dies", one("unit")),
            Side::Foe => format!("After an enemy {} dies", one("unit")),
            Side::Any => format!("After another {} dies", one("unit")),
        },
        When::Hurt => "After this takes damage and survives".into(),
        When::Wound => match t.side {
            Side::Own => format!("Whenever a friendly {} takes damage", one("unit")),
            Side::Foe => format!("Whenever an enemy {} takes damage", one("unit")),
            Side::Any => format!("Whenever a {} takes damage", one("unit")),
        },
        When::Mend if t.of.is_some() => format!("Whenever a {} is healed", one("unit")),
        When::Mend => format!("Whenever a {} is healed", one("character")),
        When::Attack => "After this attacks and survives".into(),
        When::HeroAttack => format!("Whenever {your} hero attacks"),
        When::Hide => format!("Whenever {you} play{s} a secret"),
        When::Reveal => format!("Whenever {your} secret is revealed"),
    }
}

fn snag(s: Snag) -> &'static str {
    match s {
        Snag::HeroAttacked => "your hero is attacked",
        Snag::HeroCharged => "a unit attacks your hero",
        Snag::UnitAttacked => "one of your units is attacked",
        Snag::UnitAttacks => "an enemy unit attacks",
        Snag::Attack => "an enemy attacks",
        Snag::Cast => "the enemy casts a spell",
        Snag::Play => "the enemy plays a unit",
        Snag::Fallen => "one of your units dies",
        Snag::Fatal => "your hero would die",
    }
}

pub fn describe(lib: &Library, c: &Def) -> String {
    let mut parts = vec![];
    if !c.keys.is_empty() {
        parts.push(format!("{}.", keys(c.keys).join(". ")));
    }
    match c.cheaper {
        Amount::Fixed(0) => (),
        n => {
            let (n, each) = amount(n);
            parts.push(format!("Costs {n} less{each}."));
        }
    }
    parts.extend(c.aura.iter().map(aura));
    if !c.play.is_empty() {
        let text = sentences(lib, &c.play, c.aim);
        parts.push(match c.kind {
            Kind::Unit | Kind::Weapon => format!("Play: {text}"),
            _ => text,
        });
    }
    if let Some(trap) = &c.trap {
        let when = snag(trap.when);
        let text = match trap.when {
            Snag::Fatal => "prevent it and become Immune this turn.".into(),
            _ if trap.counter => "cancel it.".into(),
            _ => lower(&sentences(lib, &trap.effects, None)),
        };
        parts.push(format!("Secret: When {when}, {text}"));
    }
    for t in &c.on {
        let text = sentences(lib, &t.effects, None);
        parts.push(format!("{}, {}", whenever(t), lower(&text)));
    }
    if !c.death.is_empty() {
        parts.push(format!("Death: {}", sentences(lib, &c.death, None)));
    }
    if c.overload > 0 {
        parts.push(format!("Overload: {}.", c.overload));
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
