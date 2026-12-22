//! What cards, finds and creatures say. The text comes from the definition the
//! rules run, so it cannot promise anything else. Each effect is a sentence of
//! its own, and "Start of your turn: Draw 1 card." is one sentence inside
//! another, so other languages can put them together the same way.
use super::{cards::*, *};

pub fn status(s: Status) -> &'static str {
    match s {
        Status::Might => "Might",
        Status::Rush => "Surge",
        Status::Grip => "Grip",
        Status::Exposed => "Exposed",
        Status::Weary => "Weary",
        Status::Leaky => "Leaky",
        Status::Venom => "Venom",
        Status::Spines => "Spines",
        Status::Crust => "Crust",
        Status::Slips => "Slips",
        Status::Anchored => "Anchored",
        Status::Echo => "Echo",
    }
}

/// Numbers as they would come out now, for a card in your hand or a creature.
pub struct Lens<'a> {
    pub run: &'a Dive,
    /// A creature. Without one it is about you.
    pub foe: Option<&'a super::Foe>,
    /// How much this copy has grown.
    pub grown: i16,
}
fn blow(lens: Option<&Lens>, n: i16) -> i16 {
    let Some(Lens { run, foe, grown }) = lens else {
        return n;
    };
    match foe {
        Some(foe) => run.blow(n, &foe.body, &run.you),
        None => run.blow(n + grown, &run.you, &Body::default()),
    }
}
fn guard(lens: Option<&Lens>, n: i16) -> i16 {
    lens.map_or(n, |l| l.run.cover(n, l.foe.map_or(&l.run.you, |f| &f.body)))
}

fn cards(n: i16) -> String {
    format!("{n} card{}", if n == 1 { "" } else { "s" })
}
fn pile(to: Pile) -> &'static str {
    match to {
        Pile::Hand => "your hand",
        Pile::Draw => "your draw pile",
        Pile::Discard => "your discard pile",
    }
}
fn each(per: Count) -> &'static str {
    match per {
        Count::Guard => "guard you have",
        Count::Hand => "other card in your hand",
        Count::Sunk => "card that sank",
        Count::Attacks => "attack you played before it this turn",
        Count::Cards => "card you played before it this turn",
        Count::Might => "Might you have",
        Count::Venom => "Venom on the target",
        Count::Foes => "enemy",
        Count::Junk => "junk card in your hand",
        Count::Air => "air you spend",
        Count::Plays => "time you played it before",
    }
}
fn often(times: i16) -> String {
    match times {
        1 => String::new(),
        2 => " twice".into(),
        n => format!(" {n} times"),
    }
}

fn hit(n: Amount, times: Amount, to: To, sap: bool, lens: Option<&Lens>) -> String {
    let whom = match to {
        To::All => " to every enemy",
        To::Random => " to a random enemy",
        _ => "",
    };
    let base = blow(lens, n.base);
    if let Some(per) = times.per {
        return format!("Deal {base} damage{whom} for each {}.", each(per));
    }
    match n.per {
        Some(Count::Guard) if n.base == 0 && n.by == 1 => {
            format!("Deal damage equal to your guard{whom}.")
        }
        Some(per) if n.base == 0 => format!("Deal {} damage{whom} for each {}.", n.by, each(per)),
        Some(per) => {
            format!(
                "Deal {} damage{whom}, plus {} for each {}.",
                n.base,
                n.by,
                each(per)
            )
        }
        None if sap => format!("Deal {base} damage{whom} and heal as much as gets through."),
        None => format!("Deal {base} damage{whom}{}.", often(times.base)),
    }
}

fn give(s: Status, n: i16, to: To) -> String {
    let name = status(s);
    match (s, to) {
        (Status::Echo, To::You) if n == 1 => "Your next attack counts twice.".into(),
        (Status::Slips, To::You) if n == 1 => "The next hit on you does nothing.".into(),
        (Status::Anchored, To::You) => "Your guard stays from turn to turn.".into(),
        (_, To::You) => format!("Gain {n} {name}."),
        (_, To::All) if !s.harmful() => format!("Every enemy gains {n} {name}."),
        (_, To::All) => format!("Apply {n} {name} to every enemy."),
        (_, To::Random) => format!("Apply {n} {name} to a random enemy."),
        (_, To::Target) => format!("Apply {n} {name}."),
    }
}

fn condition(test: If) -> String {
    match test {
        If::Kill => "If this finishes it".into(),
        If::Has(s) => format!("If it has {}", status(s)),
        If::Threat => "If it is about to attack".into(),
        If::Empty => "If your hand is empty".into(),
        If::Played(n) => format!("If you played {} this turn", cards(n)),
        If::Sunk(n) => format!("If {} sank", cards(n)),
        If::Bare => "If you have no guard".into(),
    }
}

fn effect(lib: &Library, e: &Effect, lens: Option<&Lens>) -> String {
    match *e {
        Effect::Hit { n, times, to, sap } => hit(n, times, to, sap, lens),
        Effect::Guard { n } => format!("Gain {} guard.", guard(lens, n.base)),
        Effect::DoubleGuard => "Double your guard.".into(),
        Effect::Give { status, n, to } => give(status, n.base, to),
        Effect::Draw { n } => format!("Draw {}.", cards(n.base)),
        Effect::Air { n } => format!("Gain {} air.", n.base),
        Effect::Heal { n } => format!("Heal {n}."),
        Effect::Hurt { n } => format!("Lose {n} health."),
        Effect::Add { def, n, to, .. } => {
            format!("Put {n} {} into {}.", lib.card(def).name, pile(to))
        }
        Effect::Pick { what, n } => match what {
            Pick::Sink => format!("Sink {} from your hand.", cards(n)),
            Pick::Discard => format!("Discard {}.", cards(n)),
            Pick::Tuck => format!("Put {} on top of your draw pile.", cards(n)),
            Pick::Sharpen => format!("Sharpen {} in your hand for this fight.", cards(n)),
            Pick::Copy => format!("Copy {} in your hand.", cards(n)),
            Pick::Free => format!("{} in your hand costs no air this turn.", cards(n)),
        },
        Effect::Every { what, junk } => match what {
            Pick::Sink if junk => "Sink all junk in your hand.".into(),
            Pick::Sink => "Sink the rest of your hand.".into(),
            Pick::Discard => "Discard your hand.".into(),
            Pick::Tuck => "Put your hand on top of your draw pile.".into(),
            Pick::Sharpen => "Sharpen your whole hand for this fight.".into(),
            Pick::Copy => "Copy your whole hand.".into(),
            Pick::Free => "Your hand costs no air this turn.".into(),
        },
        Effect::Double { status: s, to } => match to {
            To::You => format!("Double your {}.", status(s)),
            To::All => format!("Double the {} on every enemy.", status(s)),
            _ => format!("Double the {} on the target.", status(s)),
        },
        Effect::Grow { n } => format!("It deals {n} more each time you play it in this fight."),
        Effect::When { test, ref then } => {
            format!("{}: {}", condition(test), effects(lib, then, lens))
        }
        Effect::Call { def, .. } => format!("Calls a {}.", lib.foe(def).name),
        Effect::Pearls { n } => format!("Get {n} pearls."),
        Effect::Grown { n } => format!("Your health limit grows by {n}."),
    }
}
fn effects(lib: &Library, all: &[Effect], lens: Option<&Lens>) -> String {
    let all: Vec<_> = all.iter().map(|e| effect(lib, e, lens)).collect();
    all.join(" ")
}

fn nth(n: u8) -> String {
    match n {
        2 => "2nd".into(),
        3 => "3rd".into(),
        n => format!("{n}th"),
    }
}
fn trigger(lib: &Library, t: &Trigger) -> String {
    let when = match (t.when, t.every, t.turn) {
        (When::Turn, _, 1) => "First turn of a fight".into(),
        (When::Turn, _, n) if n > 0 => format!("Turn {n} of a fight"),
        (When::Attack, n, _) if n > 1 => format!("Every {} attack", nth(n)),
        (When::Skill, n, _) if n > 1 => format!("Every {} skill", nth(n)),
        (when, ..) => match when {
            When::Fight => "Start of a fight",
            When::Turn => "Start of your turn",
            When::End => "End of your turn",
            When::Attack => "Every attack",
            When::Skill => "Every skill",
            When::Power => "Every power",
            When::Card => "Every card",
            When::Sink => "Whenever a card sinks",
            When::Hurt => "Whenever you lose health",
            When::Kill => "Whenever an enemy falls",
            When::Shuffle => "Whenever you shuffle",
            When::Won => "After a fight",
        }
        .into(),
    };
    let first = if t.first { ", once a turn" } else { "" };
    format!("{when}{first}: {}", effects(lib, &t.effects, None))
}

/// One version of a card, with the numbers it has now if there is a lens.
pub fn face(lib: &Library, face: &Face, junk: bool, lens: Option<&Lens>) -> String {
    let mut out = vec![];
    if face.marks.contains(Marks::READY) {
        out.push("Starts in your hand.".into());
    }
    out.extend(face.effects.iter().map(|e| effect(lib, e, lens)));
    for t in &face.keeps {
        if junk {
            let what = effects(lib, &t.effects, None);
            out.push(format!("In your hand at the end of your turn: {what}"));
        } else {
            out.push(trigger(lib, t));
        }
    }
    for (mark, says) in [
        (Marks::STAYS, "Stays in your hand."),
        (Marks::SINKS, "Sinks."),
        (Marks::DRIFTS, "Drifts off."),
    ] {
        if face.marks.contains(mark) {
            out.push(says.into());
        }
    }
    if out.is_empty() {
        out.push("Is just in the way.".into());
    }
    out.join(" ")
}

pub fn find(lib: &Library, f: &Find) -> String {
    let p = &f.perks;
    let mut out = vec![];
    let mut say = |yes: bool, what: String| {
        if yes {
            out.push(what);
        }
    };
    say(p.air > 0, format!("You have {} more air each turn.", p.air));
    say(
        p.draw > 0,
        format!("Draw {} more each turn.", cards(p.draw.into())),
    );
    say(
        p.health > 0,
        format!("Your health limit grows by {}.", p.health),
    );
    say(
        p.health < 0,
        format!("Your health limit shrinks by {}.", -p.health),
    );
    say(p.mend > 0, format!("Heal {} after each fight.", p.mend));
    say(
        p.pearls > 0,
        format!("Fights pay {}% more pearls.", p.pearls),
    );
    say(
        p.pearls < 0,
        format!("Fights pay {}% fewer pearls.", -p.pearls),
    );
    say(
        p.discount > 0,
        format!("The trader takes {}% off.", p.discount),
    );
    say(
        p.choice > 0,
        format!("Choose from {} more after a fight.", cards(p.choice.into())),
    );
    say(p.rest > 0, format!("Resting heals {} more.", p.rest));
    say(p.restless, "You can no longer rest.".into());
    say(
        p.lifebuoy > 0,
        format!(
            "Once, instead of dying, you go on with {}% health.",
            p.lifebuoy
        ),
    );
    out.extend(f.keeps.iter().map(|t| trigger(lib, t)));
    out.join(" ")
}

/// What a creature's move does to you, told from your side.
pub fn act(lib: &Library, m: &Move, lens: Option<&Lens>) -> String {
    let all = m.effects.iter().map(|e| match *e {
        Effect::Hit { n, times, sap, .. } => {
            let n = blow(lens, n.base);
            let heals = if sap { " and heals by it" } else { "" };
            match times.base {
                3.. => format!("Hits {} times for {n}{heals}.", times.base),
                times => format!("Hits for {n}{}{heals}.", often(times)),
            }
        }
        Effect::Guard { n } => format!("Gains {} guard.", guard(lens, n.base)),
        Effect::Give { status: s, n, to } => {
            let (n, name) = (n.base, status(s));
            match to {
                To::You => format!("Gains {n} {name}."),
                To::All => format!("Its whole side gains {n} {name}."),
                _ => format!("You get {n} {name}."),
            }
        }
        Effect::Heal { n } => format!("Heals {n}."),
        Effect::Pearls { n } => format!("Takes {} pearls.", -n),
        _ => effect(lib, e, lens),
    });
    all.collect::<Vec<_>>().join(" ")
}

fn rarity(r: Rarity) -> &'static str {
    match r {
        Rarity::Basic => "plain",
        Rarity::Common => "common",
        Rarity::Uncommon => "uncommon",
        Rarity::Rare => "rare",
    }
}
pub fn term(lib: &Library, term: Term) -> String {
    let ballast = &lib.card(lib.ballast).name;
    match term {
        Term::Health(n) if n > 0 => format!("Heal {n}."),
        Term::Health(n) => format!("Lose {} health.", -n),
        Term::Limit(n) if n > 0 => format!("Your health limit grows by {n}."),
        Term::Limit(n) => format!("Your health limit shrinks by {}.", -n),
        Term::Pearls(n) if n > 0 => format!("Get {n} pearls."),
        Term::Pearls(n) => format!("Pay {} pearls.", -n),
        Term::Find => "Get a random find.".into(),
        Term::Card(r) => format!("Get a random {} card.", rarity(r)),
        Term::Drop => "Throw a card overboard.".into(),
        Term::Sharpen => "Sharpen a card.".into(),
        Term::Twin => "Get a second copy of a card.".into(),
        Term::Lucky(n) => format!("Sharpen {} at random.", cards(n.into())),
        Term::Ballast(n) => format!("Put {n} {ballast} into your deck."),
    }
}
pub fn offer(lib: &Library, o: &Offer) -> String {
    let all: Vec<_> = o.terms.iter().map(|&t| term(lib, t)).collect();
    if all.is_empty() {
        "Nothing happens.".into()
    } else {
        all.join(" ")
    }
}
