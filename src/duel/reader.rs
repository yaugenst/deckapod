//! Reads printed English card text into the card language. It is a small
//! hand-written parser: phrases compose, so a sentence nobody listed still works
//! if its parts do. Whatever it cannot read is reported and never guessed.
use super::cards::*;

#[derive(Default)]
pub struct Reading {
    pub card: Record,
    /// Units, weapons and extra text that only exist in this card's text.
    pub tokens: Vec<Record>,
    /// The first sentence that made no sense, if any.
    pub unread: Option<String>,
}

/// Look up another card by its printed name.
pub type Names<'a> = &'a dyn Fn(&str) -> Option<String>;

struct Word {
    seen: String,
    low: String,
}

/// Without markup, for showing to people.
pub fn plain(text: &str) -> String {
    let mut plain = String::new();
    let mut tag = false;
    for c in text.replace("[x]", "").chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            _ if tag || "$#".contains(c) => (),
            '\u{a0}' | '\n' => plain.push(' '),
            c => plain.push(c),
        }
    }
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Split into words, numbers and punctuation.
fn words(text: &str) -> Vec<Word> {
    let mut plain = String::new();
    for c in self::plain(text).chars() {
        match c {
            '*' => (),
            '_' => plain.push(' '),
            '’' => plain.push('\''),
            '“' | '”' => plain.push('"'),
            '–' => plain.push('-'),
            c => plain.push(c),
        }
    }
    // Costs come in parentheses. Anything else in them is a reminder.
    while let Some(open) = plain.find('(') {
        let close = plain[open..].find(')').map_or(plain.len(), |i| open + i);
        let inner = plain[open + 1..close].to_owned();
        let keep = inner.parse::<u8>().is_ok();
        let end = (close + 1).min(plain.len());
        plain.replace_range(open..end, if keep { &inner } else { "" });
    }
    let mut out = vec![];
    for piece in plain.split_whitespace() {
        let mut rest = piece;
        while let Some(first) = rest.chars().next() {
            let cut = if ".,;:\"!".contains(first) {
                first.len_utf8()
            } else {
                rest.find(['.', ',', ';', ':', '"', '!'])
                    .unwrap_or(rest.len())
            };
            let (word, tail) = rest.split_at(cut);
            if word != "!" {
                out.push(Word {
                    seen: word.into(),
                    low: word.to_lowercase(),
                });
            }
            rest = tail;
        }
    }
    out
}

const KEYWORDS: [(&str, Keys); 18] = [
    ("taunt", Keys::GUARD),
    ("divine shield", Keys::SHELL),
    ("divine shields", Keys::SHELL),
    ("poisonous", Keys::VENOM),
    ("lifesteal", Keys::DRAIN),
    ("rush", Keys::RUSH),
    ("charge", Keys::CHARGE),
    ("stealth", Keys::STEALTH),
    ("windfury", Keys::FLURRY),
    ("reborn", Keys::REGROW),
    ("elusive", Keys::ELUSIVE),
    ("immune", Keys::IMMUNE),
    ("can't attack", Keys::ROOTED),
    ("can't be targeted by spells or hero powers", Keys::ELUSIVE),
    ("destroy any minion damaged by this minion", Keys::VENOM),
    ("freeze any character damaged by this minion", Keys::CHILL),
    ("your hero is immune while attacking", Keys::IMMUNE),
    (
        "attacking a minion costs 1 attack instead of 1 durability",
        Keys::KEEN,
    ),
];

const TRIBES: [(&str, Tribes); 12] = [
    ("beast", Tribes::BEAST),
    ("demon", Tribes::DEMON),
    ("draenei", Tribes::DRAENEI),
    ("dragon", Tribes::DRAGON),
    ("elemental", Tribes::ELEMENTAL),
    ("mech", Tribes::MECH),
    ("murloc", Tribes::MURLOC),
    ("naga", Tribes::NAGA),
    ("pirate", Tribes::PIRATE),
    ("quilboar", Tribes::QUILBOAR),
    ("totem", Tribes::TOTEM),
    ("undead", Tribes::UNDEAD),
];

/// What the names of small creatures say about their tribe.
const KIN: [(&str, Tribes); 21] = [
    ("imp", Tribes::DEMON),
    ("whelp", Tribes::DRAGON),
    ("drake", Tribes::DRAGON),
    ("golem", Tribes::MECH),
    ("mechanical", Tribes::MECH),
    ("boar", Tribes::BEAST),
    ("hyena", Tribes::BEAST),
    ("hound", Tribes::BEAST),
    ("wolf", Tribes::BEAST),
    ("wolves", Tribes::BEAST),
    ("snake", Tribes::BEAST),
    ("panther", Tribes::BEAST),
    ("frog", Tribes::BEAST),
    ("sheep", Tribes::BEAST),
    ("squirrel", Tribes::BEAST),
    ("devilsaur", Tribes::BEAST),
    ("spider", Tribes::BEAST),
    ("cat", Tribes::BEAST),
    ("chicken", Tribes::BEAST),
    ("bear", Tribes::BEAST),
    ("raptor", Tribes::BEAST),
];

pub fn tribe(name: &str) -> Option<Tribes> {
    let low = name.to_lowercase();
    let low = if low == "mechanical" { "mech" } else { &low };
    let find = |s: &str| TRIBES.iter().find(|(t, _)| *t == s).map(|(_, t)| *t);
    find(low).or_else(|| find(low.strip_suffix('s')?))
}

fn scaled(n: Amount, by: i16) -> Option<Amount> {
    Some(match n {
        Amount::Fixed(n) => Amount::Fixed(n * by),
        Amount::Of(per) if by != 1 => Amount::Per { per, n: by },
        Amount::Of(m) => Amount::Of(m),
        Amount::Per { per, n } => Amount::Per { per, n: n * by },
        Amount::Each { each, n } => Amount::Each { each, n: n * by },
        _ => return None,
    })
}

#[derive(Clone, Copy, Default)]
struct Gains {
    attack: Amount,
    health: Amount,
    keys: Keys,
    /// "until end of turn" was part of it.
    fleeting: bool,
}

/// Whether this unit is damaged.
fn hurt() -> Amount {
    let each = Filter {
        damaged: true,
        ..Group::This.into()
    };
    Amount::Each { each, n: 1 }
}

/// A condition and how much of it is needed.
type Test = (Amount, i16);

struct Reader<'a> {
    words: Vec<Word>,
    at: usize,
    names: Names<'a>,
    card: String,
    unit: bool,
    weapon: bool,
    tokens: Vec<Record>,
    aim: Option<Filter>,
    /// Whether the player can be asked for a target here.
    aims: bool,
    /// What "it" and "them" stand for.
    it: Vec<Target>,
    /// "it" is a weapon.
    blade: bool,
}

impl Reader<'_> {
    fn done(&self) -> bool {
        self.at >= self.words.len()
    }

    /// Accept these words if they come next.
    fn say(&mut self, phrase: &str) -> bool {
        let mut at = self.at;
        for part in phrase.split(' ') {
            if self.words.get(at).is_none_or(|w| w.low != part) {
                return false;
            }
            at += 1;
        }
        self.at = at;
        true
    }
    fn any(&mut self, phrases: &[&str]) -> bool {
        phrases.iter().any(|p| self.say(p))
    }
    fn need(&mut self, phrase: &str) -> Option<()> {
        self.say(phrase).then_some(())
    }
    /// Look without moving.
    fn sees(&mut self, phrase: &str) -> bool {
        let at = self.at;
        let found = self.say(phrase);
        self.at = at;
        found
    }
    /// Run a rule, and forget everything it did if it fails.
    fn attempt<T>(&mut self, rule: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let (at, aim, it) = (self.at, self.aim, self.it.clone());
        let (tokens, blade) = (self.tokens.len(), self.blade);
        let out = rule(self);
        if out.is_none() {
            (self.at, self.aim, self.it, self.blade) = (at, aim, it, blade);
            self.tokens.truncate(tokens);
        }
        out
    }

    fn number(&mut self) -> Option<i16> {
        const NAMES: [&str; 11] = [
            "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        ];
        let word = &self.words.get(self.at)?.low;
        let n = match NAMES.iter().position(|n| n == word) {
            Some(n) => n as i16,
            None if word.starts_with(['+', '-']) => return None,
            None => word.parse().ok()?,
        };
        self.at += 1;
        Some(n)
    }
    /// "a", "an" or a number.
    fn count(&mut self) -> Option<i16> {
        if self.any(&["a", "an", "another"]) {
            Some(1)
        } else {
            self.number()
        }
    }
    /// "3", or a range such as "2-3".
    fn roll(&mut self) -> Option<Amount> {
        if let Some(n) = self.number() {
            return Some(n.into());
        }
        let (low, high) = self.words.get(self.at)?.low.split_once('-')?;
        let (low, high) = (low.parse().ok()?, high.parse().ok()?);
        self.at += 1;
        Some(Amount::Between { low, high })
    }
    /// "+3", without a slash.
    fn plus(&mut self) -> Option<i16> {
        let word = &self.words.get(self.at)?.low;
        let n = word.strip_prefix('+')?.parse().ok()?;
        self.at += 1;
        Some(n)
    }
    /// "2/2", or "+2/+2" if signed.
    fn pair(&mut self, signed: bool) -> Option<(i16, i16)> {
        let (a, b) = self.words.get(self.at)?.low.split_once('/')?;
        let part = |s: &str| {
            let bare = s.strip_prefix('+');
            if signed != bare.is_some() {
                return None;
            }
            bare.unwrap_or(s).parse().ok()
        };
        let pair = (part(a)?, part(b)?);
        self.at += 1;
        Some(pair)
    }

    fn keyword(&mut self) -> Option<Keys> {
        KEYWORDS
            .iter()
            .find(|(name, _)| self.say(name))
            .map(|k| k.1)
    }

    fn kin(&mut self) -> Option<Tribes> {
        let found = tribe(&self.words.get(self.at)?.low)?;
        self.at += 1;
        Some(found)
    }

    /// The part of a noun phrase after its article: "damaged enemy minion with
    /// 3 or less Attack".
    fn noun(&mut self, mut other: bool) -> Option<Filter> {
        let mut f = Filter::default();
        let (mut enemy, mut friendly) = (false, false);
        loop {
            if self.say("other") {
                other = true;
            } else if self.sees("enemy minion")
                || self.sees("enemy minions")
                || self.sees("enemy character")
                || self.sees("enemy characters")
            {
                self.at += 1;
                enemy = true;
            } else if self.say("friendly") {
                friendly = true;
            } else if self.say("damaged") {
                f.damaged = true;
            } else if self.say("undamaged") {
                f.undamaged = true;
            } else if self.say("frozen") {
                f.frozen = true;
            } else {
                break;
            }
        }
        let start = self.at;
        let unit = if self.any(&["minion", "minions"]) {
            true
        } else if let Some(t) = self.kin() {
            f.tribe = t;
            // "friendly Beast minion" and the like.
            self.any(&["minion", "minions"]);
            true
        } else if self.any(&["enemy", "enemies"]) {
            // "an enemy Demon"
            if let Some(t) = self.kin() {
                (enemy, f.tribe) = (true, t);
                true
            } else {
                enemy = true;
                false
            }
        } else if self.any(&["character", "characters"]) {
            false
        } else if self.any(&["hero", "heroes"]) {
            f.group = Group::Heroes;
            return (!enemy && !friendly && !other).then_some(f);
        } else {
            self.at = start;
            return None;
        };
        // On a spell, "other" means besides the target, not besides the card.
        if other && self.aim.is_some() && self.aims {
            (f.rest, other) = (true, false);
        }
        f.group = match (unit, enemy, friendly, other) {
            (true, false, false, false) => Group::Units,
            (true, false, false, true) => Group::OtherUnits,
            (true, true, _, _) => Group::EnemyUnits,
            (true, _, true, false) => Group::AllyUnits,
            (true, _, true, true) => Group::OtherAllyUnits,
            (false, false, false, false) => Group::Characters,
            (false, false, false, true) => Group::Others,
            (false, true, _, _) => Group::Enemies,
            (false, _, true, false) => Group::Allies,
            (false, _, true, true) => return None,
        };
        self.traits(&mut f);
        Some(f)
    }

    /// "with 3 or less Attack", "with Taunt", "on the battlefield".
    fn traits(&mut self, f: &mut Filter) {
        while self
            .attempt(|r| {
                if r.any(&["on the battlefield", "in play", "you control"]) {
                    return Some(());
                }
                if !r.any(&["with", "that has"]) {
                    return None;
                }
                if let Some(k) = r.keyword() {
                    f.keys |= k;
                    return Some(());
                }
                let n = r.number()?;
                if r.say("or less attack") {
                    f.max_attack = Some(n);
                } else if r.say("or more attack") {
                    f.min_attack = Some(n);
                } else {
                    r.need("attack")?;
                    (f.min_attack, f.max_attack) = (Some(n), Some(n));
                }
                Some(())
            })
            .is_some()
        {}
    }

    /// Whoever something is done to. A single unnamed one is for the player to
    /// choose where that is possible, and random where it is not.
    fn target(&mut self) -> Option<Target> {
        self.attempt(|r| {
            if r.any(&["this minion", "himself", "herself", "itself"]) {
                return Some(Target::This);
            }
            if r.any(&["your hero", "yourself"]) {
                return Some(Target::Hero);
            }
            if r.any(&["the enemy hero", "your opponent's hero", "your opponent"]) {
                return Some(Target::EnemyHero);
            }
            if r.any(&[
                "both adjacent minions",
                "adjacent minions",
                "adjacent ones",
                "the minions next to it",
                "its neighbors",
            ]) {
                let picked = r.it.contains(&Target::Picked);
                return Some(if picked {
                    Target::Beside
                } else {
                    Target::Neighbors
                });
            }
            if r.any(&["it", "that minion", "them", "him"]) {
                return match r.it[..] {
                    [one] => Some(one),
                    _ => None,
                };
            }
            if r.say("your characters") {
                return Some(Target::All(Group::Allies.into()));
            }
            if r.say("your") {
                let mut f = r.noun(false)?;
                f.group = match f.group {
                    Group::Units => Group::AllyUnits,
                    Group::OtherUnits => Group::OtherAllyUnits,
                    _ => return None,
                };
                return Some(Target::All(f));
            }
            if r.any(&["all minions except one", "all minions except a random one"]) {
                return Some(Target::Spare(Group::Units.into()));
            }
            if r.any(&["all", "each", "every", "both"]) {
                return Some(Target::All(r.noun(false)?));
            }
            if r.say("another random") {
                return Some(Target::Random(r.noun(true)?));
            }
            let start = r.at;
            if let Some(n) = r.count() {
                let another = r.words[start].low == "another";
                if r.say("random") {
                    let f = r.noun(another)?;
                    return Some(if n == 1 {
                        Target::Random(f)
                    } else {
                        Target::Few(n as u8, f)
                    });
                }
                if n != 1 {
                    return None;
                }
                let f = r.noun(another)?;
                if !r.aims {
                    return Some(Target::Random(f));
                }
                // One card asks for one target.
                if r.aim.is_some_and(|a| a != f) {
                    return None;
                }
                r.aim = Some(f);
                return Some(Target::Picked);
            }
            None
        })
    }

    /// Targets joined by "and", remembered as what "them" means.
    fn targets(&mut self) -> Option<Vec<Target>> {
        let first = if self.say("them") {
            return (!self.it.is_empty()).then(|| self.it.clone());
        } else {
            self.target()?
        };
        let mut out = vec![first];
        self.it.clone_from(&out);
        if let Some(t) = self.attempt(|r| {
            r.need("and the minions next to it")?;
            Some(if first == Target::Picked {
                Target::Beside
            } else {
                Target::Neighbors
            })
        }) {
            out.push(t);
            self.it.clone_from(&out);
        }
        Some(out)
    }

    /// Ask for a target of this sort without the text naming one.
    fn free(&mut self, group: Group) -> Option<Target> {
        if !self.aims {
            return None;
        }
        self.aim.get_or_insert(group.into());
        self.it = vec![Target::Picked];
        Some(Target::Picked)
    }

    /// "for each other friendly minion", "for each card in your hand".
    fn every(&mut self) -> Option<Amount> {
        self.attempt(|r| {
            if !r.any(&["for each", "per"]) {
                return None;
            }
            const THINGS: [(&str, Measure); 13] = [
                ("other card in your hand", Measure::OtherHand),
                ("card in your hand", Measure::Hand),
                ("card in your opponent's hand", Measure::EnemyHand),
                ("card played earlier this turn", Measure::Played),
                ("other card you've played this turn", Measure::Played),
                ("spell you've cast this turn", Measure::Spells),
                ("damage your hero has taken", Measure::Missing),
                ("attack of your weapon", Measure::Weapon),
                ("durability of your weapon", Measure::Durability),
                ("armor you have", Measure::Armor),
                ("armor", Measure::Armor),
                ("secret you control", Measure::Secrets),
                ("secret", Measure::Secrets),
            ];
            if let Some((_, m)) = THINGS.iter().find(|(s, _)| r.say(s)) {
                return Some(Amount::Of(*m));
            }
            Some(Amount::Each {
                each: r.noun(false)?,
                n: 1,
            })
        })
    }

    /// "equal to your hero's Attack" and similar.
    fn equal(&mut self) -> Option<Amount> {
        const THINGS: [(&str, Measure); 8] = [
            ("your hero's attack", Measure::HeroAttack),
            ("your armor", Measure::Armor),
            ("your weapon's attack", Measure::Weapon),
            ("the attack of your weapon", Measure::Weapon),
            ("its attack", Measure::PickedAttack),
            ("its health", Measure::PickedHealth),
            ("the number of cards in your hand", Measure::Hand),
            ("your hero's health", Measure::Health),
        ];
        self.need("equal to")?;
        let found = THINGS.iter().find(|(s, _)| self.say(s))?;
        Some(Amount::Of(found.1))
    }

    /// "+2/+2 and Taunt", "+4 Attack this turn", "Charge".
    fn gains(&mut self) -> Option<Gains> {
        self.attempt(|r| {
            let mut g = Gains::default();
            let mut first = true;
            while r
                .attempt(|r| {
                    if !first {
                        r.any(&[",", ", and", "and"]).then_some(())?;
                        r.say("and");
                    }
                    if let Some((a, h)) = r.pair(true) {
                        (g.attack, g.health) = (a.into(), h.into());
                    } else if let Some(k) = r.keyword() {
                        g.keys |= k;
                    } else if r.say("attack") {
                        g.attack = r.equal()?;
                    } else {
                        let n = r.plus()?;
                        if r.say("attack") {
                            g.attack = n.into();
                        } else {
                            r.need("health")?;
                            g.health = n.into();
                        }
                    }
                    Some(())
                })
                .is_some()
            {
                first = false;
            }
            if first {
                return None;
            }
            g.fleeting = r.any(&["this turn", "until end of turn"]);
            if let Some(each) = r.every() {
                let times = |n: Amount| match n {
                    Amount::Fixed(0) => Some(n),
                    Amount::Fixed(n) => scaled(each, n),
                    _ => None,
                };
                (g.attack, g.health) = (times(g.attack)?, times(g.health)?);
            }
            Some(g)
        })
    }

    fn buff(g: Gains, to: Target) -> Effect {
        Effect::Buff {
            attack: g.attack,
            health: g.health,
            keys: g.keys,
            fleeting: g.fleeting,
            to,
        }
    }

    /// A unit or weapon spelled out in the text: "2/2 Squire with Taunt".
    fn token(&mut self, kind: Kind) -> Option<Named> {
        self.attempt(|r| {
            let (attack, health) = r.pair(false)?;
            let mut name: Vec<String> = vec![];
            while let Some(w) = r.words.get(r.at) {
                let capital = w.seen.starts_with(|c: char| c.is_uppercase());
                let word = ["minion", "minions", "weapon", "of", "the"].contains(&w.low.as_str());
                if !capital && !word {
                    break;
                }
                name.push(w.seen.clone());
                r.at += 1;
            }
            let mut name = name.join(" ");
            if name.is_empty() {
                return None;
            }
            // Several of them are named in the plural.
            if let Some(stem) = name.strip_suffix("Wolves") {
                name = format!("{stem}Wolf");
            } else if let Some(stem) = name.strip_suffix('s').filter(|s| !s.ends_with('s')) {
                name = stem.into();
            }
            name = name[..1].to_uppercase() + &name[1..];
            let mut keys = Keys::empty();
            if r.say("with") {
                keys = r.keyword()?;
                while let Some(k) = r.attempt(|r| {
                    r.any(&["and", ","]).then_some(())?;
                    r.keyword()
                }) {
                    keys |= k;
                }
            }
            let brief = r.any(&[
                "that die at the end of the turn",
                "that dies at the end of the turn",
            ]);
            let low = name.to_lowercase();
            let mut kin = Tribes::empty();
            for word in low.split(' ') {
                kin |= tribe(word).unwrap_or_default();
                kin |= KIN
                    .iter()
                    .find(|(s, _)| *s == word)
                    .map_or(Tribes::empty(), |t| t.1);
            }
            let id = format!("{name} {attack}/{health} {} {brief}", keys.bits());
            let mut card = Record {
                id: id.clone(),
                name,
                kind,
                cost: 1,
                body: [attack, health],
                keys,
                tribe: if kind == Kind::Unit {
                    kin
                } else {
                    Tribes::empty()
                },
                token: true,
                ..Record::default()
            };
            if brief {
                card.on.push(Trigger::new(
                    When::TurnEnd,
                    Side::Own,
                    vec![Effect::Destroy(Target::This)],
                ));
            }
            r.tokens.push(card);
            Some(id.as_str().into())
        })
    }

    /// Extra text for a unit, as a card of its own.
    fn charm(&mut self, mut card: Record) -> Named {
        card.id = format!("{} charm {}", self.card, self.tokens.len());
        card.name.clone_from(&self.card);
        (card.kind, card.token) = (Kind::Charm, true);
        let named = card.id.as_str().into();
        self.tokens.push(card);
        named
    }

    /// "a random Demon", "a random spell from your opponent's class".
    fn pool(&mut self) -> Option<Pool> {
        self.attempt(|r| {
            let mut p = Pool::default();
            if let Some(n) = r.attempt(|r| {
                let n = r.number()?;
                r.need("-cost").or_else(|| r.need("cost"))?;
                Some(n)
            }) {
                (p.min_cost, p.max_cost) = (Some(n as u8), Some(n as u8));
            } else if let Some(n) = r.words.get(r.at).and_then(|w| {
                let n = w.low.strip_suffix("-cost")?;
                n.parse::<u8>().ok()
            }) {
                r.at += 1;
                (p.min_cost, p.max_cost) = (Some(n), Some(n));
            }
            if let Some(t) = r.kin() {
                (p.kind, p.tribe) = (Some(Kind::Unit), t);
                r.any(&["minion", "minions"]);
            } else if r.any(&["minion", "minions"]) {
                p.kind = Some(Kind::Unit);
            } else if r.any(&["spell", "spells"]) {
                p.kind = Some(Kind::Spell);
            } else if r.any(&["weapon", "weapons"]) {
                p.kind = Some(Kind::Weapon);
            } else if r.any(&["secret", "secrets"]) {
                (p.kind, p.trap) = (Some(Kind::Spell), true);
            } else {
                r.any(&["card", "cards"]).then_some(())?;
            }
            loop {
                if r.any(&["from your class"]) {
                    p.from = From::Class;
                } else if r.any(&["from your opponent's class"]) {
                    p.from = From::Foe;
                } else if let Some((n, more)) = r.attempt(|r| {
                    r.any(&["that costs", "that cost"]).then_some(())?;
                    let n = r.number()? as u8;
                    let more = r.say("or more");
                    (more || r.say("or less")).then_some((n, more))
                }) {
                    if more {
                        p.min_cost = Some(n);
                    } else {
                        p.max_cost = Some(n);
                    }
                } else if let Some((n, more)) = r.attempt(|r| {
                    r.need("with")?;
                    let n = r.number()?;
                    let more = r.say("or more attack");
                    (more || r.say("or less attack")).then_some((n, more))
                }) {
                    if more {
                        p.min_attack = Some(n);
                    } else {
                        p.max_attack = Some(n);
                    }
                } else {
                    return Some(p);
                }
            }
        })
    }

    fn test(&mut self) -> Option<Test> {
        self.attempt(|r| {
            r.need("if")?;
            let one = |m| (Amount::Of(m), 1);
            if r.say("it dies") {
                return Some(one(Measure::PickedDead));
            }
            if r.any(&["you have a weapon equipped", "you have a weapon"]) {
                r.blade = true;
                return Some(one(Measure::Durability));
            }
            if r.any(&["you're holding a", "you are holding a"]) {
                let held = r.kin()?;
                return Some((Amount::Held { held }, 1));
            }
            if let Some(n) = r.attempt(|r| {
                r.need("you control at least")?;
                r.number()
            }) {
                let mut each = r.noun(false)?;
                each.group = match each.group {
                    Group::Units => Group::AllyUnits,
                    Group::OtherUnits => Group::OtherAllyUnits,
                    _ => return None,
                };
                return Some((Amount::Each { each, n: 1 }, n));
            }
            if r.any(&["you control a secret", "you control any secrets"]) {
                return Some(one(Measure::Secrets));
            }
            if r.say("you control") {
                let other = r.say("another");
                (other || r.any(&["a", "an"])).then_some(())?;
                let mut each = r.noun(false)?;
                each.group = match (each.group, other) {
                    (Group::Units, false) => Group::AllyUnits,
                    (Group::Units, true) => Group::OtherAllyUnits,
                    _ => return None,
                };
                return Some((Amount::Each { each, n: 1 }, 1));
            }
            if let Some(n) = r.attempt(|r| {
                r.need("your opponent has")?;
                let n = r.number()?;
                r.need("or more minions")?;
                Some(n)
            }) {
                let each = Group::EnemyUnits.into();
                r.it = vec![Target::Random(each)];
                return Some((Amount::Each { each, n: 1 }, n));
            }
            if r.say("you have") {
                let n = r.number()?;
                if r.say("or less health") {
                    let per = Measure::Health;
                    return Some((Amount::Per { per, n: -1 }, -n));
                }
                r.need("or more health")?;
                return Some((Amount::Of(Measure::Health), n));
            }
            // "If it's a friendly Demon", "If it was already Frozen".
            r.any(&["it's", "it is", "it was already", "it was"])
                .then_some(())?;
            if r.it != [Target::Picked] {
                return None;
            }
            let picked = if r.say("frozen") {
                Filter {
                    frozen: true,
                    ..Filter::default()
                }
            } else {
                r.any(&["a", "an"]).then_some(())?;
                // This describes the target, it does not ask for one.
                r.noun(false)?
            };
            Some((Amount::Picked { picked }, 1))
        })
    }

    /// One thing that happens, or several that share a verb.
    fn effect(&mut self, out: &mut Vec<Effect>) -> Option<()> {
        let mut new = vec![];
        self.attempt(|r| r.verb(&mut new))?;
        out.append(&mut new);
        Some(())
    }

    fn verb(&mut self, out: &mut Vec<Effect>) -> Option<()> {
        // Whole sentences whose parts mean nothing on their own.
        if self.special(out).is_some() {
            return Some(());
        }
        if self.any(&["deal", "deals"]) {
            return self.damage(out);
        }
        if self.say("restore") {
            if let Some(to) = self.attempt(|r| {
                let to = r.targets()?;
                r.need("to full health")?;
                Some(to)
            }) {
                let n = Amount::Fixed(99);
                out.extend(to.into_iter().map(|to| Effect::Heal { n, to }));
                return Some(());
            }
            let n = self.number()?;
            self.need("health")?;
            let to = if self.say("to") {
                self.targets()?
            } else {
                vec![self.free(Group::Characters)?]
            };
            let n = match self.every() {
                Some(each) => scaled(each, n)?,
                None => n.into(),
            };
            out.extend(to.into_iter().map(|to| Effect::Heal { n, to }));
            return Some(());
        }
        if self.say("give your weapon") || (self.blade && self.say("give it")) {
            let g = self.gains()?;
            out.push(Effect::Sharpen {
                attack: g.attack,
                durability: g.health,
            });
            return g.keys.is_empty().then_some(());
        }
        if self.say("give") {
            let to = self.targets()?;
            if self.sees("\"") {
                self.at += 1;
                let mut inner = Record::default();
                self.scoped(|r| {
                    while !r.sees("\"") && !r.done() {
                        r.clause(&mut inner)?;
                    }
                    r.need("\"")
                })?;
                let card = self.charm(inner);
                out.extend(to.into_iter().map(|to| Effect::Attach {
                    to,
                    card: card.clone(),
                }));
                return Some(());
            }
            if let Some(n) = self.attempt(|r| {
                r.need("spell damage")?;
                r.plus()
            }) {
                let card = self.charm(Record {
                    aura: vec![Aura::Spells(n)],
                    ..Record::default()
                });
                out.extend(to.into_iter().map(|to| Effect::Attach {
                    to,
                    card: card.clone(),
                }));
                return Some(());
            }
            let g = self.gains()?;
            out.extend(to.into_iter().map(|to| Self::buff(g, to)));
            return Some(());
        }
        if self.any(&["gain control of", "take control of"]) {
            let to = if self.say("one at random") {
                let [Target::Random(f)] = self.it[..] else {
                    return None;
                };
                Target::Random(f)
            } else {
                self.target()?
            };
            let fleeting = self.any(&["until end of turn", "this turn"]);
            out.push(Effect::Steal { to, fleeting });
            if fleeting {
                // Borrowed units can attack at once.
                let keys = Keys::CHARGE;
                let g = Gains {
                    keys,
                    fleeting,
                    ..Gains::default()
                };
                out.push(Self::buff(g, to));
            }
            return Some(());
        }
        if self.any(&["gain", "gains"]) {
            if let Some(n) = self.attempt(|r| {
                let n = r.number()?;
                r.need("armor")?;
                Some(n)
            }) {
                let n = match self.every() {
                    Some(each) => scaled(each, n)?,
                    None => n.into(),
                };
                out.push(Effect::Armor(n));
                return Some(());
            }
            if self.any(&["an empty mana crystal", "a mana crystal"]) {
                out.push(Effect::Crystal(1));
                return Some(());
            }
            if let Some(n) = self.attempt(|r| {
                let n = r.number()?;
                r.any(&["mana crystals", "mana crystal", "mana"])
                    .then_some(())?;
                Some(n)
            }) {
                if self.any(&["this turn only", "this turn"]) {
                    out.push(Effect::Mana(n as u8));
                } else {
                    // Full ones, unlike the empty kind.
                    out.push(Effect::Crystal(n as i8));
                    out.push(Effect::Mana(n as u8));
                }
                return Some(());
            }
            if self.weapon {
                let n = self.plus()?;
                self.need("durability")?;
                out.push(Effect::Sharpen {
                    attack: 0.into(),
                    durability: n.into(),
                });
                return Some(());
            }
            let g = self.gains()?;
            self.unit.then_some(())?;
            out.push(Self::buff(g, Target::This));
            return Some(());
        }
        if self.any(&["draw", "draws"]) {
            if let Some(cards) = self.attempt(|r| {
                let n = r.count()?;
                let what = r.pool()?;
                r.need("from your deck")?;
                Some((what, n))
            }) {
                out.push(Effect::Fetch {
                    what: Pool {
                        from: From::Any,
                        ..cards.0
                    },
                    n: cards.1.into(),
                    less: 0,
                });
                return Some(());
            }
            if let Some(less) = self.attempt(|r| {
                r.need("a card . that card costs")?;
                let n = r.number()?;
                r.need("less").map(|()| n)
            }) {
                out.push(Effect::Fetch {
                    what: Pool {
                        from: From::Any,
                        ..Pool::default()
                    },
                    n: 1.into(),
                    less: less as i8,
                });
                return Some(());
            }
            if self.say("cards until you have as many in hand as your opponent") {
                out.push(Effect::Draw(Amount::Of(Measure::HandGap)));
                return Some(());
            }
            let n = self.count()?;
            self.any(&["cards", "card"]).then_some(())?;
            let n = match self.every() {
                Some(each) => scaled(each, n)?,
                None => n.into(),
            };
            out.push(Effect::Draw(n));
            return Some(());
        }
        if self.say("destroy") {
            if self.any(&["your opponent's weapon", "the enemy weapon"]) {
                out.push(Effect::Rival(vec![Effect::Disarm]));
                return Some(());
            }
            if self.say("your weapon") {
                out.push(Effect::Disarm);
                return Some(());
            }
            if self.any(&["all enemy secrets", "your opponent's secrets"]) {
                out.push(Effect::Rival(vec![Effect::Expose]));
                return Some(());
            }
            if self.say("one of your mana crystals") {
                out.push(Effect::Crystal(-1));
                return Some(());
            }
            let to = self.targets()?;
            out.extend(to.into_iter().map(Effect::Destroy));
            return Some(());
        }
        if self.say("silence") {
            let to = self.targets()?;
            out.extend(to.into_iter().map(Effect::Silence));
            return Some(());
        }
        if self.say("freeze") {
            let to = self.targets()?;
            out.extend(to.into_iter().map(Effect::Freeze));
            return Some(());
        }
        if self.say("return") {
            let to = self.targets()?;
            self.say("from the battlefield");
            self.any(&[
                "to your hand",
                "to its owner's hand",
                "to their owner's hand",
                "to your opponent's hand",
                "to their owners' hands",
            ])
            .then_some(())?;
            let less = self.attempt(|r| {
                r.any(&[". it costs", "and it costs"]).then_some(())?;
                let n = r.number()? as i8;
                if r.say("more") {
                    return Some(-n);
                }
                r.need("less").map(|()| n)
            });
            let less = less.unwrap_or(0);
            out.extend(to.into_iter().map(|to| Effect::Return { to, less }));
            return Some(());
        }
        if self.say("summon") {
            return self.summon(out);
        }
        if self.say("equip") {
            self.any(&["a", "an"]).then_some(())?;
            let card = self.token(Kind::Weapon)?;
            out.push(Effect::Equip(card));
            return Some(());
        }
        if self.say("transform") {
            let to = self.target()?;
            self.need("into")?;
            let mut options = vec![];
            loop {
                self.any(&["a", "an"]).then_some(())?;
                let card = self.token(Kind::Unit)?;
                options.push(Effect::Transform { to, card });
                if !self.say("or") {
                    break;
                }
            }
            if options.len() > 1 {
                // Settle on who before settling on what.
                if matches!(to, Target::Random(_)) {
                    out.push(Effect::Lottery(options));
                    return Some(());
                }
                return None;
            }
            out.append(&mut options);
            return Some(());
        }
        if self.say("discard") {
            if self.say("your hand") {
                out.push(Effect::Discard(Amount::Fixed(10)));
                return Some(());
            }
            let n = self.count()?;
            self.any(&["random card", "random cards"]).then_some(())?;
            out.push(Effect::Discard(n.into()));
            return Some(());
        }
        if self.any(&["change", "set", "reduce"]) {
            return self.set(out);
        }
        if self.say("double") {
            let mut to = self.possessive()?;
            let attack = self.say("attack");
            if !attack {
                self.need("health")?;
            }
            // The doubled amount is only known for a picked unit.
            let to = to.pop().filter(|t| *t == Target::Picked && to.is_empty())?;
            let n = |yes: bool, m| if yes { Amount::Of(m) } else { 0.into() };
            out.push(Effect::Buff {
                attack: n(attack, Measure::PickedAttack),
                health: n(!attack, Measure::PickedHealth),
                keys: Keys::empty(),
                fleeting: false,
                to,
            });
            return Some(());
        }
        let get = self.say("get");
        if get || self.say("add") {
            let n = self.count()?;
            if self.say("random") {
                let what = self.pool()?;
                (get || self.say("to your hand")).then_some(())?;
                out.push(Effect::Conjure {
                    what,
                    n: n.into(),
                    hand: true,
                });
                return Some(());
            }
            let card = self.known()?;
            self.any(&["spells", "spell", "card", "cards"]);
            (get || self.say("to your hand")).then_some(())?;
            out.push(Effect::Gain { card, n: n.into() });
            return Some(());
        }
        if self.say("discover") {
            self.any(&["a", "an"]).then_some(())?;
            if !self.aims {
                return None;
            }
            let what = self.pool()?;
            // "Discover a copy of", "from your deck" and so on differ.
            out.push(Effect::Discover(what));
            return Some(());
        }
        None
    }

    /// 'Fireball' in quotes, by name.
    fn known(&mut self) -> Option<Named> {
        self.attempt(|r| {
            let mut name = String::new();
            let first = &r.words.get(r.at)?.seen;
            first.strip_prefix('\'')?;
            loop {
                let word = &r.words.get(r.at)?.seen;
                r.at += 1;
                if !name.is_empty() {
                    name.push(' ');
                }
                name += word;
                if word.ends_with('\'') {
                    break;
                }
            }
            let key = (r.names)(name.trim_matches('\''))?;
            Some(key.as_str().into())
        })
    }

    /// "a minion's", "ALL minions'", or "the Health of ALL minions" is handled
    /// by the caller.
    fn possessive(&mut self) -> Option<Vec<Target>> {
        for i in self.at..self.words.len().min(self.at + 6) {
            if let Some(stem) = self.words[i].low.strip_suffix("'s") {
                self.words[i].low = stem.to_owned();
                return self.targets();
            }
        }
        self.targets()
    }

    fn set(&mut self, out: &mut Vec<Effect>) -> Option<()> {
        // "the Health of ALL minions to 1"
        if let Some((attack, to)) = self.attempt(|r| {
            r.need("the")?;
            let attack = r.say("attack");
            if !attack {
                r.need("health")?;
            }
            r.need("of")?;
            Some((attack, r.targets()?))
        }) {
            self.need("to")?;
            let n = self.number()?;
            out.extend(to.into_iter().map(|to| Self::fix(attack, n.into(), to)));
            return Some(());
        }
        let to = if self.say("its") {
            self.it.clone()
        } else {
            self.possessive()?
        };
        let attack = self.say("attack");
        if !attack {
            self.any(&["health", "remaining health"]).then_some(())?;
        }
        self.need("to")?;
        let n = if self.say("be equal to its health") && attack {
            Amount::Of(Measure::PickedHealth)
        } else {
            self.number()?.into()
        };
        out.extend(to.into_iter().map(|to| Self::fix(attack, n, to)));
        Some(())
    }

    fn fix(attack: bool, n: Amount, to: Target) -> Effect {
        Effect::Set {
            attack: attack.then_some(n),
            health: (!attack).then_some(n),
            to,
        }
    }

    fn damage(&mut self, out: &mut Vec<Effect>) -> Option<()> {
        // "damage equal to your hero's Attack to a minion"
        if self.say("damage") {
            let n = self.equal()?;
            self.need("to")?;
            let to = self.targets()?;
            out.extend(to.into_iter().map(|to| Effect::Damage { n, to }));
            return Some(());
        }
        let n = self.roll()?;
        // The second size of a hit often leaves the word out.
        let said = self.say("damage");
        if !said && !self.sees("instead") {
            return None;
        }
        if self.any(&["randomly split among", "randomly split between"]) {
            let Some(Target::All(among)) = self.target() else {
                return None;
            };
            out.push(Effect::Split { n, among });
            return Some(());
        }
        let to = if self.say("to") {
            self.targets()?
        } else if !self.it.is_empty() && self.sees("instead") {
            self.it.clone()
        } else {
            vec![self.free(Group::Characters)?]
        };
        let n = match (self.every(), n) {
            (Some(each), Amount::Fixed(n)) => scaled(each, n)?,
            (Some(_), _) => return None,
            _ => n,
        };
        out.extend(to.iter().map(|&to| Effect::Damage { n, to }));
        // "and $1 damage to all other enemies"
        while let Some(more) = self.attempt(|r| {
            r.any(&["and", ", and"]).then_some(())?;
            let n = r.roll()?;
            r.need("damage to")?;
            Some((n, r.target()?))
        }) {
            out.push(Effect::Damage {
                n: more.0,
                to: more.1,
            });
        }
        Some(())
    }

    fn summon(&mut self, out: &mut Vec<Effect>) -> Option<()> {
        let mut new = vec![];
        if self.say("a copy of") {
            let of = self.target()?;
            new.push(Effect::Copy { of, hand: false });
        } else if let Some((what, n)) = self.attempt(|r| {
            let n = r.count()?;
            r.need("random")?;
            Some((r.pool()?, n))
        }) {
            new.push(Effect::Conjure {
                what: Pool {
                    kind: Some(Kind::Unit),
                    ..what
                },
                n: n.into(),
                hand: false,
            });
        } else {
            let n = self.count().unwrap_or(7);
            let counted = n != 7;
            let card = self.token(Kind::Unit)?;
            // Without a number they fill the board, and the text says so.
            if !counted {
                self.need("until your side of the battlefield is full")?;
            }
            new.push(Effect::Summon { card, n: n.into() });
        }
        if self.say("as the new target") {
            new.push(Effect::Redirect(Target::Newest));
        } else if self.say("for your opponent") {
            new = vec![Effect::Rival(new)];
        } else {
            self.any(&["to the battlefield", "into the battlefield"]);
        }
        out.append(&mut new);
        Some(())
    }

    /// Sentences that are easier to list than to take apart.
    fn special(&mut self, out: &mut Vec<Effect>) -> Option<()> {
        self.attempt(|r| {
            let all = |group: Group| Target::All(group.into());
            let new = if r.say("your opponent draws") {
                let n = r.count()?;
                r.any(&["cards", "card"]).then_some(())?;
                vec![Effect::Rival(vec![Effect::Draw(n.into())])]
            } else if r.say("each player draws") {
                let n: Amount = r.count()?.into();
                r.any(&["cards", "card"]).then_some(())?;
                vec![Effect::Draw(n), Effect::Rival(vec![Effect::Draw(n)])]
            } else if r.say("give your opponent a mana crystal") {
                vec![Effect::Rival(vec![Effect::Crystal(1)])]
            } else if r.any(&["remove", "your opponent's weapon loses"]) {
                let n = r.number()?;
                r.need("durability")?;
                r.say("from your opponent's weapon");
                let durability = Amount::Fixed(-n);
                vec![Effect::Rival(vec![Effect::Sharpen {
                    attack: 0.into(),
                    durability,
                }])]
            } else if r.say("this loses") {
                let n = r.number()?;
                r.need("durability")?;
                vec![Effect::Sharpen {
                    attack: 0.into(),
                    durability: Amount::Fixed(-n),
                }]
            } else if r.say("swap the attack and health of") {
                vec![Effect::Swap(r.target()?)]
            } else if r.say("choose a minion and become a copy of it") {
                r.aims.then_some(())?;
                r.aim = Some(Group::OtherUnits.into());
                vec![Effect::Mimic(Target::Picked)]
            } else if r.say("destroy your weapon and deal its damage to all enemies") {
                vec![
                    Effect::Damage {
                        n: Amount::Of(Measure::Weapon),
                        to: all(Group::Enemies),
                    },
                    Effect::Disarm,
                ]
            } else if r.say("destroy your opponent's weapon and draw cards equal to its durability")
            {
                vec![
                    Effect::Draw(Amount::Of(Measure::EnemyDurability)),
                    Effect::Rival(vec![Effect::Disarm]),
                ]
            } else if r.say("destroy both adjacent minions and gain their attack and health") {
                vec![
                    Effect::Buff {
                        attack: Amount::Of(Measure::NextAttack),
                        health: Amount::Of(Measure::NextHealth),
                        keys: Keys::empty(),
                        fleeting: false,
                        to: Target::This,
                    },
                    Effect::Destroy(Target::Neighbors),
                ]
            } else if r
                .say("look at the top 3 cards of your deck . draw one and discard the others")
            {
                vec![Effect::Dig(3)]
            } else if r.say("you have a") {
                let chance = r
                    .words
                    .get(r.at)?
                    .low
                    .strip_suffix('%')?
                    .parse::<i16>()
                    .ok()?;
                r.at += 1;
                r.need("chance to draw an extra card")?;
                vec![Effect::If {
                    have: Amount::Between { low: 1, high: 100 },
                    at_least: 101 - chance,
                    then: vec![Effect::Draw(1.into())],
                    otherwise: vec![],
                }]
            } else if r.say("force") {
                let to = r.target()?;
                r.need("to deal its damage to the minions next to it")?;
                (to == Target::Picked).then_some(())?;
                vec![Effect::Damage {
                    n: Amount::Of(Measure::PickedAttack),
                    to: Target::Beside,
                }]
            } else if r.say("destroy a friendly minion and deal its attack damage to") {
                r.aims.then_some(())?;
                r.aim = Some(Group::AllyUnits.into());
                let to = r.target()?;
                vec![
                    Effect::Damage {
                        n: Amount::Of(Measure::PickedAttack),
                        to,
                    },
                    Effect::Destroy(Target::Picked),
                ]
            } else if r.say("all minions lose divine shield . gain") {
                let (a, h) = r.pair(true)?;
                r.need("for each shield lost")?;
                let each = Filter {
                    keys: Keys::SHELL,
                    ..Group::Units.into()
                };
                vec![
                    Effect::Buff {
                        attack: Amount::Each { each, n: a },
                        health: Amount::Each { each, n: h },
                        keys: Keys::empty(),
                        fleeting: false,
                        to: Target::This,
                    },
                    Effect::Strip {
                        keys: Keys::SHELL,
                        to: all(Group::Units),
                    },
                ]
            } else if r.say("all minions lose") {
                let keys = r.keyword()?;
                let to = all(Group::Units);
                vec![Effect::Strip { keys, to }]
            } else if r.say("put a copy of a random card in your opponent's hand into your hand") {
                vec![Effect::Spy {
                    deck: false,
                    n: 1.into(),
                }]
            } else if r.say("copy") {
                let n = r.count()?;
                r.any(&["cards", "card"]).then_some(())?;
                r.any(&["in", "from"]).then_some(())?;
                r.need("your opponent's deck and add")?;
                r.any(&["them", "it"]).then_some(())?;
                r.need("to your hand")?;
                vec![Effect::Spy {
                    deck: true,
                    n: n.into(),
                }]
            } else if r.any(&["the next", "your next"]) {
                let trap = r.say("secret");
                let kind = if trap || r.say("spell") {
                    Kind::Spell
                } else if r.say("minion") {
                    Kind::Unit
                } else {
                    return None;
                };
                r.any(&["you cast this turn", "you play this turn", "this turn"])
                    .then_some(())?;
                r.any(&["costs", "cost"]).then_some(())?;
                let n = r.number()? as u8;
                let less = if r.say("less") {
                    n
                } else if n == 0 {
                    99
                } else {
                    return None;
                };
                vec![Effect::Promise { less, kind, trap }]
            } else if r.say("for each enemy minion , summon a") {
                let card = r.token(Kind::Unit)?;
                let each = Group::EnemyUnits.into();
                vec![Effect::Summon {
                    card,
                    n: Amount::Each { each, n: 1 },
                }]
            } else if r.say("instead it attacks another random character") {
                vec![Effect::Redirect(Target::Random(Filter {
                    rest: true,
                    ..Group::Others.into()
                }))]
            } else if r.say("return it to life with 1 health") {
                vec![Effect::Revive { health: Some(1) }]
            } else if r.say("return it to the battlefield") {
                vec![Effect::Revive { health: None }]
            } else if r.say("give your minions stealth until your next turn") {
                let to = all(Group::AllyUnits);
                let lapse = Effect::Strip {
                    keys: Keys::STEALTH,
                    to: Target::This,
                };
                let card = r.charm(Record {
                    keys: Keys::STEALTH,
                    on: vec![Trigger::new(When::TurnStart, Side::Own, vec![lapse])],
                    ..Record::default()
                });
                let g = Gains {
                    keys: Keys::STEALTH,
                    ..Gains::default()
                };
                vec![Self::buff(g, to), Effect::Attach { to, card }]
            } else if r.say("give a friendly minion") {
                r.aims.then_some(())?;
                let (a, h) = r.pair(true)?;
                r.need("until end of turn . then , it dies . horribly")?;
                r.aim = Some(Group::AllyUnits.into());
                let dies = vec![Effect::Destroy(Target::This)];
                let card = r.charm(Record {
                    on: vec![Trigger::new(When::TurnEnd, Side::Any, dies)],
                    ..Record::default()
                });
                let to = Target::Picked;
                let g = Gains {
                    attack: a.into(),
                    health: h.into(),
                    ..Gains::default()
                };
                vec![Self::buff(g, to), Effect::Attach { to, card }]
            } else if r.say("choose") {
                // "Choose an enemy minion. At the start of your turn, destroy it."
                let to = r.target()?;
                let foe = r.aim?.group == Group::EnemyUnits;
                r.need(".")?;
                let mut inner = Record::default();
                r.scoped(|r| {
                    if r.say("when that minion is destroyed ,") {
                        return r.effect(&mut inner.death);
                    }
                    if r.say("whenever it attacks ,") {
                        let mut then = vec![];
                        r.effect(&mut then)?;
                        inner.on.push(Trigger::new(When::Attack, Side::Own, then));
                        return Some(());
                    }
                    r.need("at the start of your turn ,")?;
                    let side = if foe { Side::Foe } else { Side::Own };
                    let mut then = vec![];
                    r.effect(&mut then)?;
                    inner.on.push(Trigger::new(When::TurnStart, side, then));
                    Some(())
                })?;
                let card = r.charm(inner);
                vec![Effect::Attach { to, card }]
            } else {
                return None;
            };
            out.extend(new);
            Some(())
        })
    }

    /// Read text that belongs to a unit already in play.
    fn scoped<T>(&mut self, rule: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let kept = (self.unit, self.aims, self.aim, self.it.clone());
        (self.unit, self.aims, self.it) = (true, false, vec![Target::This]);
        let out = rule(self);
        (self.unit, self.aims, self.aim, self.it) = kept;
        out
    }

    /// Effects joined into one sentence. A second sentence can replace the
    /// first: "Deal 2 damage. Combo: Deal 4 damage instead."
    fn sentence(&mut self, out: &mut Vec<Effect>) -> Option<()> {
        self.attempt(|r| {
            let test = if r.say("combo :") {
                Some((Amount::Of(Measure::Played), 1))
            } else {
                let test = r.test();
                if test.is_some() {
                    r.say(",");
                }
                test
            };
            let mut new = vec![];
            let survives = test.is_none() && r.say("if it survives ,");
            loop {
                let bare = test.is_some() && r.it.len() == 1;
                if r.effect(&mut new).is_none() {
                    // "Combo: +4 Attack instead."
                    let to = r.it.first().copied().filter(|_| bare && new.is_empty())?;
                    let g = r.gains()?;
                    new.push(Self::buff(g, to));
                }
                let at = r.at;
                if !r.any(&[", then", "and then", "then", ", and", "and", ","]) {
                    break;
                }
                // The join may belong to whatever comes next.
                if r.attempt(|r| r.effect(&mut vec![])).is_none() {
                    r.at = at;
                    break;
                }
                r.at = at;
                r.any(&[", then", "and then", "then", ", and", "and", ","]);
            }
            let Some((have, at_least)) = test else {
                if survives {
                    out.push(Effect::If {
                        have: Amount::Of(Measure::PickedDead),
                        at_least: 1,
                        then: vec![],
                        otherwise: new,
                    });
                } else {
                    out.append(&mut new);
                }
                return Some(());
            };
            let mut otherwise = vec![];
            if r.say("instead") {
                otherwise.push(out.pop()?);
            } else if r.any(&[". otherwise ,", ". otherwise", ", otherwise"]) {
                r.blade = false;
                r.effect(&mut otherwise)?;
            }
            out.push(Effect::If {
                have,
                at_least,
                then: new,
                otherwise,
            });
            Some(())
        })
    }

    /// Sentences until something else begins.
    fn section(&mut self) -> Option<Vec<Effect>> {
        let mut out = vec![];
        self.sentence(&mut out)?;
        loop {
            let at = self.at;
            if !self.say(".") {
                break;
            }
            if self.sentence(&mut out).is_none() {
                self.at = at;
                break;
            }
        }
        Some(out)
    }

    fn event(&mut self) -> Option<Trigger> {
        self.attempt(|r| {
            let t = |when, side| Some(Trigger::new(when, side, vec![]));
            if r.say("at the start of your turn") {
                return t(When::TurnStart, Side::Own);
            }
            if r.say("at the end of your turn") {
                return t(When::TurnEnd, Side::Own);
            }
            if r.any(&["at the end of each turn", "at the end of every turn"]) {
                return t(When::TurnEnd, Side::Any);
            }
            if r.any(&["at the start of each turn", "at the start of every turn"]) {
                return t(When::TurnStart, Side::Any);
            }
            let after = r.say("after");
            if !after && !r.any(&["whenever", "when"]) {
                return None;
            }
            if r.say("you cast a spell") {
                return t(if after { When::Cast } else { When::Casting }, Side::Own);
            }
            if r.say("your opponent casts a spell") {
                return t(if after { When::Cast } else { When::Casting }, Side::Foe);
            }
            if r.say("you play a card with overload") {
                return t(When::Overload, Side::Own);
            }
            if r.say("you play a card") {
                return t(When::Play, Side::Own);
            }
            if r.any(&["this minion takes damage", "this takes damage"]) {
                let mut trigger = Trigger::new(When::Wound, Side::Own, vec![]);
                trigger.of = Some(Group::This.into());
                return Some(trigger);
            }
            if after && r.any(&["this minion survives damage", "this survives damage"]) {
                return t(When::Hurt, Side::Own);
            }
            if after && r.any(&["this minion attacks", "this attacks"]) {
                return t(When::Attack, Side::Own);
            }
            if r.any(&["your hero attacks"]) {
                r.it = vec![Target::Hero];
                return t(When::HeroAttack, Side::Own);
            }
            if r.any(&["a secret is played"]) {
                return t(When::Hide, Side::Any);
            }
            if r.any(&["a secret is revealed"]) {
                return t(When::Reveal, Side::Any);
            }
            r.it = vec![Target::It];
            let enter = if after { When::Summon } else { When::Summoning };
            if r.any(&["you summon a", "you summon an", "you summon another"]) {
                let f = r.noun(false)?;
                let mut trigger = Trigger::new(enter, Side::Own, vec![]);
                trigger.tribe = f.tribe;
                if (f.min_attack, f.max_attack) != (None, None) {
                    trigger.of = Some(f);
                }
                return Some(trigger);
            }
            let any = r.any(&["a", "an", "another"]);
            let f = any.then(|| r.noun(false))??;
            let side = match f.group {
                Group::Units | Group::OtherUnits | Group::Characters => Side::Any,
                Group::AllyUnits | Group::OtherAllyUnits | Group::Allies => Side::Own,
                Group::EnemyUnits | Group::Enemies => Side::Foe,
                _ => return None,
            };
            let unit = !matches!(f.group, Group::Characters | Group::Allies | Group::Enemies);
            let when = if r.any(&["dies", "is destroyed"]) && unit {
                r.it = vec![];
                When::AllyDeath
            } else if r.say("takes damage") && unit {
                When::Wound
            } else if r.say("is healed") {
                When::Mend
            } else if r.say("is summoned") && unit {
                enter
            } else {
                return None;
            };
            let mut trigger = Trigger::new(when, side, vec![]);
            trigger.tribe = f.tribe;
            if when == When::Mend && unit {
                trigger.of = Some(Group::Units.into());
            }
            Some(trigger)
        })
    }

    fn trap(&mut self) -> Option<Trap> {
        self.attempt(|r| {
            r.any(&["when", "after", "as soon as"]).then_some(())?;
            const SNAGS: [(&str, Snag); 11] = [
                ("an enemy attacks your hero", Snag::HeroAttacked),
                ("your hero is attacked", Snag::HeroAttacked),
                ("a minion attacks your hero", Snag::HeroCharged),
                ("one of your minions is attacked", Snag::UnitAttacked),
                ("an enemy minion attacks", Snag::UnitAttacks),
                ("an enemy attacks", Snag::Attack),
                ("your opponent casts a spell", Snag::Cast),
                ("your opponent plays a minion", Snag::Play),
                ("a friendly minion dies", Snag::Fallen),
                ("one of your minions dies", Snag::Fallen),
                ("your hero takes fatal damage", Snag::Fatal),
            ];
            let when = SNAGS.iter().find(|(s, _)| r.say(s))?.1;
            r.say(",");
            let mut trap = Trap {
                when,
                counter: false,
                effects: vec![],
            };
            match when {
                Snag::Cast if r.say("counter it") => trap.counter = true,
                Snag::Cast => return None,
                Snag::Fatal => r.need("prevent it and become immune this turn")?,
                _ => {
                    (r.unit, r.aims) = (false, false);
                    r.it = vec![Target::It];
                    trap.effects = r.section()?;
                }
            }
            Some(trap)
        })
    }

    fn aura(&mut self) -> Option<Aura> {
        self.attempt(|r| {
            // "Your spells cost (1) less."
            let start = r.at;
            let side = if r.say("your") {
                Some(Side::Own)
            } else if r.any(&["enemy", "your opponent's"]) {
                Some(Side::Foe)
            } else if r.say("all") {
                Some(Side::Any)
            } else {
                None
            };
            if let Some(side) = side {
                let kind = if r.say("spells") {
                    Some(Some(Kind::Spell))
                } else if r.say("minions") {
                    Some(Some(Kind::Unit))
                } else if r.say("weapons") {
                    Some(Some(Kind::Weapon))
                } else {
                    r.say("cards").then_some(None)
                };
                if let Some(kind) = kind
                    && r.say("cost")
                {
                    let n = r.number()? as i8;
                    let n = if r.say("more") {
                        -n
                    } else {
                        r.need("less")?;
                        n
                    };
                    let mut floor = 0;
                    if r.any(&[", but not less than", "but not less than"]) {
                        floor = r.number()? as u8;
                    }
                    return Some(Aura::Cheaper {
                        n,
                        kind,
                        side,
                        floor,
                    });
                }
            }
            r.at = start;
            if r.any(&["your weapon has", "your weapons have"]) {
                let n = r.plus()?;
                r.need("attack")?;
                return Some(Aura::Weapon { n, have: None });
            }
            let to = if r.any(&["has", "this minion has", "this has"]) {
                Target::This
            } else {
                // Not a target anyone picks.
                let to = r.scoped(|r| r.target())?;
                r.any(&["have", "has"]).then_some(())?;
                to
            };
            let g = r.gains()?;
            let have = if r.any(&[
                "while you have a weapon equipped",
                "while you have a weapon",
            ]) {
                Some(Amount::Of(Measure::Durability))
            } else if to == Target::This && r.say("while damaged") {
                Some(hurt())
            } else {
                None
            };
            if !matches!(to, Target::This | Target::Neighbors | Target::All(_)) || g.fleeting {
                return None;
            }
            Some(Aura::Bonus {
                attack: g.attack,
                health: g.health,
                keys: g.keys,
                to,
                have,
            })
        })
    }

    fn modes(&mut self) -> Option<Vec<Mode>> {
        let mut modes = vec![];
        let mut last: Vec<Target> = vec![];
        let mut asked = None;
        loop {
            let start = self.at;
            (self.aim, self.it) = (None, vec![]);
            let mut effects = vec![];
            if self.sentence(&mut effects).is_none() {
                // The second mode can leave out what the first one said.
                self.aim = asked;
                let to = match last[..] {
                    [one] => one,
                    _ if self.unit => {
                        self.aim = None;
                        Target::This
                    }
                    _ => return None,
                };
                if let Some(g) = self.gains() {
                    effects.push(Self::buff(g, to));
                } else {
                    let n = self.roll()?;
                    self.need("damage")?;
                    if self.say("to") {
                        self.aim = None;
                        let to = self.targets()?;
                        effects.extend(to.into_iter().map(|to| Effect::Damage { n, to }));
                    } else {
                        effects.push(Effect::Damage { n, to });
                    }
                    if self.say("and") {
                        self.effect(&mut effects)?;
                    }
                }
            }
            if self.unit && self.aim.is_none() {
                last = vec![];
            } else {
                last.clone_from(&self.it);
            }
            asked = self.aim;
            let said: Vec<_> = self.words[start..self.at]
                .iter()
                .map(|w| w.seen.as_str())
                .collect();
            modes.push(Mode {
                name: said.join(" "),
                aim: self.aim.take(),
                effects,
            });
            if !self.any(&["; or", ", or"]) {
                break;
            }
        }
        (modes.len() > 1).then_some(modes)
    }

    /// One statement at the top level of a card.
    fn clause(&mut self, out: &mut Record) -> Option<()> {
        if self.any(&[".", ","]) {
            return Some(());
        }
        self.attempt(|r| {
            if let Some(k) = r.keyword() {
                out.keys |= k;
                return Some(());
            }
            if r.say("spell damage") {
                out.aura.push(Aura::Spells(r.plus()?));
                return Some(());
            }
            if r.any(&["overload :", "overload"]) {
                out.overload = r.number()? as u8;
                return Some(());
            }
            if r.say("secret :") {
                out.trap = Some(r.trap()?);
                return Some(());
            }
            if r.any(&["choose one -", "choose one:"]) {
                let modes = r.modes()?;
                out.play.push(Effect::Choose(modes));
                return Some(());
            }
            if r.say("enrage :") {
                if let Some(Aura::Weapon { n, .. }) = r.aura() {
                    let have = Some(hurt());
                    out.aura.push(Aura::Weapon { n, have });
                    return Some(());
                }
                let g = r.gains()?;
                out.aura.push(Aura::Bonus {
                    attack: g.attack,
                    health: g.health,
                    keys: g.keys,
                    to: Target::This,
                    have: Some(hurt()),
                });
                return Some(());
            }
            if r.say("costs") {
                let n = r.number()?;
                r.need("less")?;
                out.cheaper = scaled(r.every()?, n)?;
                return Some(());
            }
            let both = r.say("battlecry and deathrattle :");
            if both || r.say("deathrattle :") {
                let (aims, it) = (r.aims, std::mem::take(&mut r.it));
                r.aims = false;
                let effects = r.section()?;
                (r.aims, r.it) = (aims, it);
                if both {
                    out.play.extend(effects.iter().cloned());
                }
                out.death.extend(effects);
                return Some(());
            }
            if let Some(mut trigger) = r.event() {
                let aims = std::mem::replace(&mut r.aims, false);
                r.say(",");
                let test = r.test();
                if test.is_some() {
                    r.say(",");
                }
                let effects = r.section()?;
                trigger.effects = match test {
                    Some((have, at_least)) => vec![Effect::If {
                        have,
                        at_least,
                        then: effects,
                        otherwise: vec![],
                    }],
                    None => effects,
                };
                r.aims = aims;
                out.on.push(trigger);
                return Some(());
            }
            if r.say("if you control a secret at the end of your turn ,") {
                let aims = std::mem::replace(&mut r.aims, false);
                let then = r.section()?;
                r.aims = aims;
                let gated = Effect::If {
                    have: Amount::Of(Measure::Secrets),
                    at_least: 1,
                    then,
                    otherwise: vec![],
                };
                out.on
                    .push(Trigger::new(When::TurnEnd, Side::Own, vec![gated]));
                return Some(());
            }
            if let Some(aura) = r.attempt(|r| r.aura().filter(|_| r.unit)) {
                out.aura.push(aura);
                return Some(());
            }
            let cry = r.say("battlecry :");
            let combo = r.sees("combo :");
            if out.kind != Kind::Spell && !cry && !combo {
                return None;
            }
            let fresh = r.aim.is_none();
            r.sentence(&mut out.play)?;
            // The combo alone asks for the target.
            out.combo |= combo && fresh && r.aim.is_some();
            // More sentences of the same battlecry.
            while out.kind != Kind::Spell {
                let at = r.at;
                if !r.say(".") || r.sees("combo :") || r.sentence(&mut out.play).is_none() {
                    r.at = at;
                    break;
                }
            }
            Some(())
        })
    }
}

/// Fill in everything that `text` says about this card.
pub fn read(card: Record, text: &str, names: Names) -> Reading {
    let mut r = Reader {
        words: words(text),
        at: 0,
        names,
        card: card.name.clone(),
        unit: card.kind == Kind::Unit,
        weapon: card.kind == Kind::Weapon,
        tokens: vec![],
        aim: None,
        aims: true,
        it: vec![],
        blade: false,
    };
    let mut out = Reading {
        card,
        ..Reading::default()
    };
    // Everything before the statement read last, in case it was only half read.
    let mut before = (out.card.clone(), r.aim, 0);
    while !r.done() {
        let (at, aim) = (r.at, r.aim);
        let kept = out.card.clone();
        if r.clause(&mut out.card).is_some() {
            // Bare keywords stand on their own, whatever follows.
            let bare = kept.keys != out.card.keys || r.words[at].low == "spell";
            before = if bare {
                (out.card.clone(), r.aim, r.at)
            } else {
                (kept, aim, at)
            };
            continue;
        }
        let mut start = r.at;
        if start > 0 && r.words[start - 1].low != "." {
            (out.card, r.aim, start) = before.clone();
        }
        // Skip the sentence and go on, so the rest can still count.
        while !r.done() && !r.say(".") {
            r.at += 1;
        }
        let said: Vec<_> = r.words[start..r.at].iter().map(|w| &*w.seen).collect();
        out.unread.get_or_insert(said.join(" "));
    }
    out.card.aim = r.aim;
    out.tokens = r.tokens;
    out
}
