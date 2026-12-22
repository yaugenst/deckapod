//! The words on a card, written from what it does. Keywords are left to the
//! page, which shows them with a mark of their own. Costs stand in braces.
use super::cards::{
    Ability, Act, Amount, Def, Effect, Filter, Kind, Lend, Library, Side, To, What, When,
};
use bitflags::Flags;

fn keys<F: Flags>(keys: &F) -> String {
    let names: Vec<_> = (keys.iter_names())
        .map(|(name, _)| name.to_ascii_lowercase().replace('_', " "))
        .collect();
    names.join(" and ")
}
fn counted(n: u8, one: &str, many: &str) -> String {
    match n {
        1 => format!("a {one}"),
        n => format!("{n} {many}"),
    }
}
fn number(n: Amount) -> String {
    match n {
        Amount::Fixed(n) => n.to_string(),
        Amount::Each { each } => format!("1 for each {}", noun(&each)),
    }
}

/// What a filter lets through, without an article.
fn noun(f: &Filter) -> String {
    let mut words = String::new();
    if f.other {
        words += "other ";
    }
    if f.fighting {
        words += "attacking or blocking ";
    }
    words += match f.what {
        What::Creature => "creature",
        What::Enchantment => "enchantment",
        What::Any => "creature or player",
        What::Player => "player",
        What::Spell => "spell",
        What::Buried => "creature card from your graveyard",
    };
    if !f.with.is_empty() {
        words += &format!(" with {}", keys(&f.with));
    }
    if !f.without.is_empty() {
        words += &format!(" without {}", keys(&f.without));
    }
    if let Some(n) = f.max_power {
        words += &format!(" with {n} power or less");
    }
    if let Some(n) = f.min_power {
        words += &format!(" with {n} power or more");
    }
    match f.side {
        Some(Side::Yours) => words += " of yours",
        Some(Side::Theirs) => words += " of the other player",
        None => {}
    }
    words
}
fn aim(f: &Filter) -> String {
    let noun = noun(f);
    let vowel = noun.starts_with(['a', 'e', 'i', 'o', 'u']);
    format!("{} {noun}", if vowel { "an" } else { "a" })
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    let first = chars.next().map(|c| c.to_ascii_uppercase());
    first.into_iter().chain(chars).collect()
}

fn effect(lib: &Library, e: &Effect, aims: &[Filter]) -> String {
    let to = match e.to {
        To::Aim => aims.first().map_or(String::new(), aim),
        To::Second => aims.get(1).map_or(String::new(), aim),
        To::This => "this".into(),
        To::You => "you".into(),
        To::Opponent => "the other player".into(),
        To::All(f) => format!("each {}", noun(&f)),
    };
    let you = e.to == To::You;
    // "Draw a card", but "the other player draws a card".
    let does = |verb: &str, rest: &str| {
        if you {
            format!("{verb} {rest}")
        } else {
            format!("{to} {verb}s {rest}")
        }
    };
    match e.act {
        Act::Damage { n } => format!("deal {} damage to {to}", number(n)),
        Act::Destroy => format!("destroy {to}"),
        Act::Exile => format!("remove {to} from the match"),
        Act::Bounce => format!("return {to} to its owner’s hand"),
        Act::Counter { unless: 0 } => format!("counter {to}"),
        Act::Counter { unless } => format!("counter {to} unless its owner pays {{{unless}}}"),
        Act::Draw { n } => does("draw", &counted(n, "card", "cards")),
        Act::Discard { n } => does("discard", &counted(n, "card", "cards")),
        Act::Gain { n } => does("gain", &format!("{} life", number(n))),
        Act::Lose { n } if you => format!("you lose {} life", number(n)),
        Act::Lose { n } => format!("{to} loses {} life", number(n)),
        Act::Pump {
            power,
            toughness,
            keys: gained,
        } => {
            let mut what = String::new();
            if power != 0 || toughness != 0 {
                let sign = if power < 0 || toughness < 0 { '-' } else { '+' };
                what = format!("{sign}{}/{sign}{}", power.abs(), toughness.abs());
            }
            if !gained.is_empty() {
                what += if what.is_empty() { "" } else { " and " };
                what += &keys(&gained);
            }
            if e.to == To::This {
                format!("this gets {what} this turn")
            } else {
                format!("give {to} {what} this turn")
            }
        }
        Act::Grow { n } => format!("give {to} +{n}/+{n} for good"),
        Act::Token { card, n } => {
            let def = lib.card(card.id);
            let [power, toughness] = def.body;
            let what = format!("{power}/{toughness} {}", def.name);
            match n {
                1 => format!("put a {what} on the table"),
                n => format!("put {n} {what}s on the table"),
            }
        }
        Act::Tap => format!("tap {to}"),
        Act::Freeze => format!("tap {to}. It stays tapped in its next turn"),
        Act::Scry { n: 1 } => {
            "look at the top card of your deck. It stays there or goes to the bottom".into()
        }
        Act::Scry { n } => format!(
            "look at the top {n} cards of your deck. Each stays there or goes to the bottom"
        ),
        Act::Settle => "put a basic land from your deck on the table, tapped".into(),
        Act::Salvage => format!("return {to} to your hand"),
        Act::Fight => "a creature of yours fights one of the other player".into(),
        Act::Fog => "nobody deals combat damage this turn".into(),
        Act::Sacrifice => format!("{to} gives up a creature of their choice"),
    }
}
fn list(lib: &Library, effects: &[Effect], aims: &[Filter]) -> Vec<String> {
    effects.iter().map(|e| effect(lib, e, aims)).collect()
}

fn ability(lib: &Library, a: &Ability) -> String {
    let what = list(lib, &a.effects, &a.aims).join(". ");
    let lead = match a.when {
        When::Enters => "When this enters, ",
        When::Dies => "When this dies, ",
        When::Attacks => "When this attacks, ",
        When::Hits => "When this damages a player in combat, ",
        When::Cast => "Whenever you cast an instant or a sorcery, ",
        When::Joins => "When another creature of yours enters, ",
        When::Falls => "When another creature of yours dies, ",
        When::Dawn => "At the start of your turn, ",
        When::Use => {
            let mut price = vec![];
            if a.cost.total() > 0 {
                let text = a.cost.to_string();
                price.push(text.chars().map(|c| format!("{{{c}}}")).collect());
            }
            if a.tap {
                price.push("Tap this".to_owned());
            }
            if a.sacrifice {
                price.push("Give this up".to_owned());
            }
            return format!("{}: {}.", price.join(", "), capital(&what));
        }
    };
    format!("{lead}{what}.")
}

fn lend(def: &Def, lend: &Lend) -> String {
    let who = match (def.is_aura(), lend.other) {
        (true, _) => "The creature",
        (false, true) => "Your other creatures",
        (false, false) => "Your creatures",
    };
    let s = if def.is_aura() { "s" } else { "" };
    if lend.held {
        return format!("{who} can’t attack or block.");
    }
    let mut gets = vec![];
    if lend.power != 0 || lend.toughness != 0 {
        gets.push(format!("get{s} {:+}/{:+}", lend.power, lend.toughness));
    }
    if !lend.keys.is_empty() {
        gets.push(format!("have {}", keys(&lend.keys)));
    }
    format!("{who} {}.", gets.join(" and "))
}

pub fn describe(lib: &Library, def: &Def) -> String {
    let mut out: Vec<String> = vec![];
    if def.is_aura() {
        out.push(format!("Put this on {}.", aim(&def.aims[0])));
    }
    for text in list(lib, &def.effects, &def.aims) {
        out.push(format!("{}.", capital(&text)));
    }
    out.extend(def.lend.as_ref().map(|l| lend(def, l)));
    out.extend(def.abilities.iter().map(|a| ability(lib, a)));
    if def.kind == Kind::Land && def.slow {
        out.push("Enters tapped.".into());
    }
    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_say_what_they_do() {
        let lib = Library::standard();
        let text = |id: &str| describe(lib, lib.card(lib.find(id).expect("a card")));
        for (id, words) in [
            ("flare", "Deal 2 damage to a creature or player."),
            ("choppy", "Counter a spell unless its owner pays {3}."),
            (
                "powdermonkey",
                "Give this up: Deal 1 damage to a creature or player.",
            ),
            ("cinder", "{E}: This gets +1/+0 this turn."),
            ("scurvy", "Give a creature -2/-2 this turn."),
            (
                "overboard",
                "Remove an attacking or blocking creature from the match.",
            ),
            ("fullsail", "Your creatures get +1/+1."),
            (
                "becalmed",
                "Put this on a creature. The creature can’t attack or block.",
            ),
            ("debt", "Draw 2 cards. You lose 2 life."),
            ("skerry", "Enters tapped."),
            ("snapper", ""),
        ] {
            assert_eq!(text(id), words);
        }
        for card in &lib.cards {
            let words = describe(lib, card);
            assert!(!words.contains("  ") && !words.contains(" ."), "{words}");
        }
    }
}
