//! What shells, bottles and guests say. Like the duel's cards, the text comes
//! from the definition the rules run, so it cannot promise anything else.
use super::{cards::*, *};

pub fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::High => "High card",
        Kind::Pair => "Pair",
        Kind::TwoPair => "Two pair",
        Kind::Three => "Three of a kind",
        Kind::Straight => "Straight",
        Kind::Flush => "Flush",
        Kind::FullHouse => "Full house",
        Kind::Four => "Four of a kind",
        Kind::StraightFlush => "Straight flush",
        Kind::Five => "Five of a kind",
    }
}
fn a_kind(k: Kind) -> String {
    match k {
        Kind::TwoPair | Kind::Three | Kind::Four | Kind::Five => kind(k).to_lowercase(),
        _ => format!("a {}", kind(k).to_lowercase()),
    }
}
fn suit(suit: Suit, many: bool) -> &'static str {
    match (suit, many) {
        (Suit::Clubs, false) => "club",
        (Suit::Clubs, true) => "clubs",
        (Suit::Spades, false) => "spade",
        (Suit::Spades, true) => "spades",
        (Suit::Diamonds, false) => "diamond",
        (Suit::Diamonds, true) => "diamonds",
        (Suit::Hearts, false) => "heart",
        (Suit::Hearts, true) => "hearts",
    }
}

/// Up to two decimals, and none it can do without.
pub fn number(n: f64) -> String {
    let n = (n * 100.).round() / 100.;
    format!("{n}").replace('-', "−")
}
fn pearls(n: i16) -> String {
    format!("{n} pearl{}", if n == 1 { "" } else { "s" })
}
fn cards(n: u8) -> String {
    if n == 1 {
        "1 card".into()
    } else {
        format!("Up to {n} cards")
    }
}

fn card(t: &Test) -> String {
    let what = match (t.suit, t.ranks) {
        (Some(s), _) => suit(s, false).into(),
        (_, Some(Ranks::COURT)) => "court card".into(),
        (_, Some(Ranks::EVEN)) => "2, 4, 6, 8 or 10".into(),
        (_, Some(Ranks::ODD)) => "ace, 3, 5, 7 or 9".into(),
        (_, Some(ranks)) => match ranks.0.trailing_zeros() {
            11 => "jack".into(),
            12 => "queen".into(),
            13 => "king".into(),
            14 => "ace".into(),
            n => n.to_string(),
        },
        _ => "card".to_string(),
    };
    if t.coated {
        format!("{what} with a coat")
    } else {
        what
    }
}

fn condition(t: &Test) -> String {
    let mut parts = vec![];
    if let Some(k) = t.contains {
        parts.push(format!("if the hand contains {}", a_kind(k)));
    }
    if let Some(n) = t.max_cards {
        parts.push(format!("if you play {n} cards or fewer"));
    }
    if let Some(n) = t.min_cards {
        let more = if u32::from(n) < PLAY { " or more" } else { "" };
        parts.push(format!("if you play {n} cards{more}"));
    }
    if t.last_hand {
        parts.push("on the last hand of a tide".into());
    }
    if t.no_discards {
        parts.push("when you have no discards left".into());
    }
    if t.fresh {
        parts.push("if this kind of hand is new to this tide".into());
    }
    parts.iter().map(|p| format!(" {p}")).collect()
}

fn each(per: Count) -> &'static str {
    match per {
        Count::Shells => " for each shell you have",
        Count::Gaps => " for each free place on the shelf and its own",
        Count::FivePearls => " for every 5 pearls you have",
        Count::Discards => " for each discard left",
        Count::Deck => " for each card left to draw",
        Count::Coated => " for each card with a coat in your deck",
        Count::Level => " for each star of the hand you play",
    }
}

fn effect(e: &Effect, grown: f64) -> Option<String> {
    let amount = |a: Amount| match a {
        Amount::Fixed(n) => n,
        Amount::Word(Word::Grown) => grown,
    };
    let per = e.per.map_or("", each);
    let gain = match e.act {
        Act::Points(a) => format!("+{} points{per}", number(amount(a))),
        Act::Mult(a) => format!("+{} mult{per}", number(amount(a))),
        Act::Times(a) if e.per.is_some() => {
            format!("×1 mult, and {} more{per}", number(amount(a)))
        }
        Act::Times(a) => format!("×{} mult", number(amount(a))),
        Act::Pearls(n) => format!("{}{per}", pearls(n)),
        Act::Again(n) => {
            let who = if e.test.first {
                "The first scored card".into()
            } else {
                format!("Each scored {}", card(&e.test))
            };
            let times = if n == 1 {
                "once more".into()
            } else {
                format!("{n} more times")
            };
            return Some(format!("{who} counts {times}."));
        }
        Act::Grow(n) => {
            let when = match e.when {
                When::Hand => format!(
                    "with each hand you play{}",
                    condition(&e.test).replace(" if the hand contains", " that contains")
                ),
                When::Card => format!("with each scored {}", card(&e.test)),
                When::Discard => format!("with each discarded {}", card(&e.test)),
                When::Star => "with each star you get".into(),
                When::Start => "when a tide comes in".into(),
                When::End => "when a tide is beaten".into(),
                _ => return None,
            };
            return Some(format!("Grows by {} {when}.", number(n)));
        }
        Act::Break => {
            let odds = e
                .odds
                .map_or(String::new(), |n| format!("1 in {n} chance to burst"));
            return Some(format!("{odds} when a tide is beaten."));
        }
        Act::Eat(n) => {
            return Some(format!(
                "When a tide comes in, it eats the shell to its right and grows by {}.",
                number(n)
            ));
        }
    };
    let condition = condition(&e.test);
    Some(match e.when {
        When::Card => format!("Each scored {} gives {gain}{condition}.", card(&e.test)),
        When::Held => format!(
            "Each {} left in your hand gives {gain}{condition}.",
            card(&e.test)
        ),
        When::Discard => format!("Each discarded {} gives {gain}{condition}.", card(&e.test)),
        When::Mult => format!("Whenever another shell adds mult, {gain}{condition}."),
        When::End => format!("{gain} when a tide is beaten."),
        When::Start => format!("{gain} when a tide comes in."),
        _ => format!("{gain}{condition}."),
    })
}

fn signed(n: i8) -> String {
    if n < 0 {
        format!("−{}", -n)
    } else {
        format!("+{n}")
    }
}

/// `grown` is what the shell has grown to by now.
pub fn shell(s: &Shell, grown: f64) -> String {
    let mut parts: Vec<String> = vec![];
    let mut order: Vec<_> = s.effects.iter().collect();
    // What it is worth comes before how it grows.
    order.sort_by_key(|e| matches!(e.act, Act::Grow(_) | Act::Eat(_) | Act::Break));
    parts.extend(order.iter().filter_map(|e| effect(e, grown)));
    match s.link {
        Some(Link::Double) => parts.push("The shell to its right does everything twice.".into()),
        Some(Link::Right) => parts.push("Acts as the shell to its right.".into()),
        Some(Link::First) => parts.push("Acts as the leftmost shell.".into()),
        None => {}
    }
    let r = s.rules;
    let plural = |n: i8, one: &str, many: &str| {
        format!("{} {}", signed(n), if n.abs() == 1 { one } else { many })
    };
    if r.hand != 0 {
        parts.push(format!("{} in your hand.", plural(r.hand, "card", "cards")));
    }
    if r.hands != 0 {
        parts.push(format!("{} each tide.", plural(r.hands, "hand", "hands")));
    }
    if r.discards != 0 {
        parts.push(format!(
            "{} each tide.",
            plural(r.discards, "discard", "discards")
        ));
    }
    if r.short {
        parts.push("Straights and flushes need only 4 cards.".into());
    }
    if r.skips {
        parts.push("Straights may skip a rank between two cards.".into());
    }
    if r.blend {
        parts.push("Suits of one color count as the same suit.".into());
    }
    if r.every {
        parts.push("Every card you play scores.".into());
    }
    parts.join(" ")
}

pub fn coat_name(coat: Coat) -> &'static str {
    match coat {
        Coat::None => "",
        Coat::Sandy => "Sandy",
        Coat::Coral => "Coral",
        Coat::Glass => "Glass",
        Coat::Anchor => "Anchored",
        Coat::Gilded => "Gilded",
        Coat::Foamy => "Foamy",
        Coat::Echo => "Echoing",
    }
}
pub fn coat(coat: Coat) -> String {
    match coat {
        Coat::None => String::new(),
        Coat::Sandy => format!("+{} points when it scores.", number(SANDY)),
        Coat::Coral => format!("+{} mult when it scores.", number(CORAL)),
        Coat::Glass => format!(
            "×{} mult when it scores, then a 1 in {BRITTLE} chance to shatter.",
            number(GLASS)
        ),
        Coat::Anchor => format!("×{} mult while it stays in your hand.", number(ANCHOR)),
        Coat::Gilded => format!(
            "{} if it is in your hand when the tide is beaten.",
            pearls(GILDED)
        ),
        Coat::Foamy => "Counts as every suit.".into(),
        Coat::Echo => "Scores twice.".into(),
    }
}

pub fn bottle(b: &Bottle) -> String {
    let who = cards(b.cards);
    let s = if b.cards == 1 { "s" } else { "" };
    match b.pour {
        Pour::Coat(c) => {
            let become_ = if b.cards == 1 { "becomes" } else { "become" };
            format!(
                "{who} {become_} {}. {}",
                coat_name(c).to_lowercase(),
                coat(c)
            )
        }
        Pour::Dye(to) => format!("{who} turn{s} into {}.", suit(to, true)),
        Pour::Raise => format!(
            "{who} go{} up by one rank.",
            if b.cards == 1 { "es" } else { "" }
        ),
        Pour::Destroy => format!("{who} leave{s} your deck for good."),
        Pour::Copy => format!("{who} get{s} a twin in your hand and deck."),
        Pour::Riches(n) => format!("Doubles your pearls, by {n} at most."),
        Pour::Shell => "A random shell, if there is room on your shelf.".into(),
        Pour::Star => "A star for the kind of hand you have played most.".into(),
    }
}

/// `ink` is the suit it takes, once that is known.
pub fn guest(g: &Guest, ink: Option<Suit>) -> String {
    let mut parts = vec![];
    if g.inks {
        let what = ink.map_or("One suit", |s| match s {
            Suit::Clubs => "Clubs",
            Suit::Spades => "Spades",
            Suit::Diamonds => "Diamonds",
            Suit::Hearts => "Hearts",
        });
        let s = if ink.is_none() { "s" } else { "" };
        parts.push(format!("{what} score{s} nothing."));
    }
    if g.courts {
        parts.push("Jacks, queens and kings score nothing.".into());
    }
    if let Some(n) = g.height {
        parts.push(format!("The tide is {} times as high.", number(n)));
    }
    if g.hand != 0 {
        parts.push(
            format!("You hold {} fewer cards.", -g.hand).replace("1 fewer cards", "1 card less"),
        );
    }
    if g.hands != 0 {
        parts.push(
            format!("You play {} fewer hands.", -g.hands).replace("1 fewer hands", "1 hand less"),
        );
    }
    if g.no_discards {
        parts.push("No discards.".into());
    }
    if g.steals > 0 {
        parts.push(format!("Steals {} random cards after each hand.", g.steals));
    }
    if g.once {
        parts.push("Each kind of hand scores only once.".into());
    }
    if g.min_cards > 0 {
        parts.push(format!("Every hand needs {} cards.", g.min_cards));
    }
    if g.toll > 0 {
        parts.push(format!("Each card you play costs {}.", pearls(g.toll)));
    }
    if g.pinches {
        parts.push("Holds one of your shells shut during each hand.".into());
    }
    if g.halves {
        parts.push("Hands start with half their points and mult.".into());
    }
    parts.join(" ")
}
