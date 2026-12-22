//! The duel as numbers. See `crate::learn`.
//!
//! Seats, targets and board slots are always given from the reader's side, and
//! moves by position: the card in hand, the slot it is aimed at. Which card
//! that is stands in a column of its own, as a card number.
use super::{cards::*, import::Imported, *};
use crate::{
    learn::{Batch, Games, Guide, Learn, Options, Row},
    search::Settings,
};
use anyhow::{Context, Result, ensure};
use rand::{SeedableRng, rngs::StdRng};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
};

/// Card numbers. Zero is an empty place, one a card that is face down.
const DOWN: i32 = 1;
const FIRST: i32 = 2;

/// None, my hero, their hero, my line, their line.
const TARGETS: usize = 3 + 2 * BOARD;
const BLOWS: usize = BOARD + 1;
const PLACES: usize = BOARD + 1;
const OPENING: usize = 4;
const PLAY: usize = 0;
const ATTACK: usize = PLAY + HAND * TARGETS * PLACES;
const POWER: usize = ATTACK + BLOWS * BLOWS;
const PICK: usize = POWER + TARGETS;
const AIM: usize = PICK + 3;
const KEEP: usize = AIM + TARGETS;
const END: usize = KEEP + (1 << OPENING);
const MOVES: usize = END + 1;

const SIDE: usize = 26;
const UNIT: usize = 12 + KEYS;
const KEYS: usize = 14;
/// Cards of an enemy that nobody has seen: deck, hand and secrets.
const UNSEEN: usize = DECK + HAND + SECRETS;

fn target_name(i: usize) -> String {
    match i {
        0 => "nothing".into(),
        1 => "my hero".into(),
        2 => "their hero".into(),
        _ if i < 3 + BOARD => format!("my unit {}", i - 3),
        _ => format!("their unit {}", i - 3 - BOARD),
    }
}

/// What a list of effects does, added up without looking at the table. It is
/// only a rough idea of a card, for telling apart cards never seen before.
const GIST: [&str; 16] = [
    "damage", "sweep", "heal", "armor", "attack", "health", "keywords", "remove", "disable",
    "bodies", "cards", "discard", "mana", "weapon", "choice", "other",
];
fn gist(lib: &Library, effects: &[Effect]) -> [f32; GIST.len()] {
    let mut out = [0.; GIST.len()];
    add_gist(lib, effects, 1., &mut out);
    out
}
fn add_gist(lib: &Library, effects: &[Effect], times: f32, out: &mut [f32; GIST.len()]) {
    let n = |amount: &Amount| match *amount {
        Amount::Fixed(n) => f32::from(n),
        Amount::Each { n, .. } | Amount::Per { n, .. } => 2. * f32::from(n),
        Amount::Between { low, high } => f32::from(low + high) / 2.,
        Amount::Of(_) | Amount::Picked { .. } | Amount::Held { .. } => 1.,
    };
    // Whether it is meant for my own side.
    let mine = |to: &Target| {
        let group = match to {
            Target::This | Target::Hero | Target::Neighbors => return true,
            Target::All(f) | Target::Random(f) | Target::Few(_, f) | Target::Spare(f) => f.group,
            _ => return false,
        };
        matches!(
            group,
            Group::Allies | Group::AllyUnits | Group::OtherAllyUnits | Group::This
        )
    };
    let side = |to: &Target| if mine(to) { -1. } else { 1. };
    for effect in effects {
        let mut add = |i: usize, x: f32| out[i] += times * x;
        match effect {
            Effect::Damage { n: amount, to } => {
                let all = matches!(to, Target::All(_) | Target::Spare(_));
                add(usize::from(all), side(to) * n(amount));
            }
            Effect::Split { n: amount, .. } => add(0, n(amount)),
            Effect::Heal { n: amount, .. } => add(2, n(amount)),
            Effect::Armor(amount) => add(3, n(amount)),
            Effect::Buff {
                attack,
                health,
                keys,
                ..
            } => {
                add(4, n(attack));
                add(5, n(health));
                add(6, keys.bits().count_ones() as f32);
            }
            Effect::Destroy(to)
            | Effect::Return { to, .. }
            | Effect::Steal { to, .. }
            | Effect::Transform { to, .. } => add(7, side(to)),
            Effect::Freeze(to) | Effect::Silence(to) | Effect::Strip { to, .. } => {
                add(8, side(to));
            }
            Effect::Summon { card, n: amount } => {
                let body = &lib[card.id];
                add(9, n(amount) * f32::from(body.attack + body.health) / 2.);
            }
            Effect::Conjure {
                n: amount,
                hand: false,
                ..
            } => add(9, 3. * n(amount)),
            Effect::Copy { hand: false, .. } | Effect::Rally(_) | Effect::Revive { .. } => {
                add(9, 2.);
            }
            Effect::Draw(amount)
            | Effect::Fetch { n: amount, .. }
            | Effect::Conjure { n: amount, .. }
            | Effect::Spy { n: amount, .. }
            | Effect::Gain { n: amount, .. } => add(10, n(amount)),
            Effect::Discover(_) | Effect::Dig(_) | Effect::Copy { .. } => add(10, 1.),
            Effect::Discard(amount) => add(11, n(amount)),
            Effect::Mana(n) => add(12, f32::from(*n)),
            Effect::Crystal(n) => add(12, f32::from(*n)),
            Effect::Promise { less, .. } => add(12, f32::from(*less)),
            Effect::Equip(card) => {
                let body = &lib[card.id];
                add(13, f32::from(body.attack * body.health) / 2.);
            }
            Effect::Sharpen { attack, durability } => add(13, n(attack) + n(durability)),
            Effect::Disarm => add(13, -1.),
            Effect::Choose(modes) => {
                add(14, 1.);
                for mode in modes {
                    add_gist(lib, &mode.effects, times / modes.len() as f32, out);
                }
            }
            Effect::Lottery(effects) => {
                add_gist(lib, effects, times / effects.len() as f32, out);
            }
            Effect::Repeat { times: n, effects } => {
                let n = match n {
                    Amount::Fixed(n) => f32::from(*n),
                    _ => 2.,
                };
                add_gist(lib, effects, times * n, out);
            }
            Effect::Rival(effects) => add_gist(lib, effects, -times, out),
            Effect::If {
                then, otherwise, ..
            } => {
                add_gist(lib, then, times / 2., out);
                add_gist(lib, otherwise, times / 2., out);
            }
            Effect::Set { .. }
            | Effect::Swap(_)
            | Effect::Mimic(_)
            | Effect::Attach { .. }
            | Effect::Expose
            | Effect::Inherit(_)
            | Effect::Redirect(_)
            | Effect::Strike
            | Effect::Spring(_) => add(15, 1.),
        }
    }
}

/// Keeps every column near the size of one.
fn put(out: &mut Row<f32>, x: impl Into<f32>, scale: f32) {
    out.put((x.into() / scale).clamp(-10., 10.));
}

const KINDS: [(&str, Kind); 5] = [
    ("unit", Kind::Unit),
    ("spell", Kind::Spell),
    ("weapon", Kind::Weapon),
    ("power", Kind::Power),
    ("charm", Kind::Charm),
];

fn traits() -> Vec<String> {
    let own = |s: &str| s.to_owned();
    let mut out: Vec<_> = KINDS.iter().map(|k| own(k.0)).collect();
    out.extend(
        [
            "face down",
            "cost",
            "attack",
            "health",
            "token",
            "aimed",
            "secret",
            "overload",
            "aura",
        ]
        .map(own),
    );
    out.extend(Keys::all().iter_names().map(|(n, _)| n.to_lowercase()));
    out.extend(Tribes::all().iter_names().map(|(n, _)| n.to_lowercase()));
    for part in ["play", "death", "trigger"] {
        out.extend(GIST.iter().map(|g| format!("{part} {g}")));
    }
    out
}

fn printed(lib: &Library, card: &Def, out: &mut Row<f32>) {
    out.put_all(KINDS.iter().map(|k| f32::from(k.1 == card.kind)));
    out.put(0.);
    put(out, card.cost, 10.);
    put(out, card.attack, 10.);
    put(out, card.health, 10.);
    out.flag(card.token);
    out.flag(card.aim.is_some());
    out.flag(card.trap.is_some());
    put(out, card.overload, 5.);
    out.flag(!card.aura.is_empty());
    out.put_all(Keys::all().iter().map(|k| card.keys.contains(k).into()));
    let tribes = Tribes::all().iter();
    out.put_all(tribes.map(|t| card.tribe.contains(t).into()));
    let trap = card.trap.iter().flat_map(|t| &t.effects).cloned();
    let triggers = card.on.iter().flat_map(|t| &t.effects).cloned();
    let later: Vec<Effect> = triggers.chain(trap).collect();
    for effects in [&card.play, &card.death, &later] {
        for x in gist(lib, effects) {
            put(out, x, 5.);
        }
    }
}

pub struct Rules {
    lib: &'static Library,
    /// Each side gets one of these at random.
    decks: Vec<Deck>,
}

fn number(id: CardId) -> i32 {
    FIRST + i32::from(id.0)
}

impl Duel {
    /// Where a target stands, seen from one side.
    fn spot(&self, seat: u8, who: Option<Who>) -> usize {
        match who {
            None => 0,
            Some(Who::Hero(s)) => 1 + usize::from(s != seat),
            Some(Who::Unit(uid)) => {
                let (s, slot) = self.find(uid).expect("a legal target is in play");
                3 + usize::from(s != seat) * BOARD + slot
            }
        }
    }

    fn write_side(&self, seat: u8, out: &mut Row<f32>) {
        let p = self.player(seat);
        put(out, p.health, 30.);
        put(out, p.armor, 30.);
        put(out, p.mana, 10.);
        put(out, p.crystals, 10.);
        put(out, p.locked, 10.);
        put(out, p.owed, 10.);
        put(out, p.fatigue, 10.);
        put(out, p.spells, 10.);
        put(out, p.played, 10.);
        out.flag(p.powered);
        put(out, if p.armed() { p.weapon.attack } else { 0 }, 10.);
        put(out, p.weapon.durability, 10.);
        put(out, self.swing(seat), 10.);
        put(out, p.fleeting, 10.);
        put(out, p.swings, 2.);
        out.flag(p.frozen);
        out.flag(p.immune);
        put(out, p.focus, 5.);
        put(out, p.edge, 5.);
        put(out, p.hand.len() as u8, 10.);
        put(out, p.deck.len() as u8, 40.);
        put(out, p.secrets.len() as u8, 5.);
        let less = |wanted: &dyn Fn(Promise) -> bool| {
            let promise = p.promise.filter(|&p| wanted(p));
            promise.map_or(0, |p| p.less)
        };
        put(out, less(&|p| p.kind == Kind::Unit), 5.);
        put(out, less(&|p| p.kind == Kind::Spell && !p.trap), 5.);
        put(out, less(&|p| p.trap), 5.);
        put(out, less(&|p| p.kind == Kind::Weapon), 5.);
    }

    fn write_board(&self, seat: u8, out: &mut Row<f32>) {
        let board = &self.player(seat).board;
        for (slot, u) in board.iter().enumerate() {
            out.put(1.);
            put(out, self.power(seat, slot), 10.);
            put(out, u.fleeting, 10.);
            put(out, u.health, 10.);
            put(out, u.max, 10.);
            put(out, u.swings, 2.);
            out.flag(self.side == seat && self.ready(seat, slot));
            out.flag(u.fresh);
            out.flag(u.frozen);
            out.flag(u.silent);
            out.flag(u.doomed);
            out.flag(u.loan);
            let keys = u.abilities();
            out.put_all(Keys::all().iter().map(|k| keys.contains(k).into()));
        }
        out.skip((BOARD - board.len()) * UNIT);
    }
}

fn write_cards(cards: impl Iterator<Item = i32>, room: usize, out: &mut Row<i32>) {
    let mut left = room;
    for card in cards {
        out.put(card);
        left -= 1;
    }
    out.skip(left);
}

/// Cards whose places are unknown, in an order that says nothing.
fn write_pile(cards: impl Iterator<Item = CardId>, room: usize, out: &mut Row<i32>) {
    let mut sorted: List<CardId, UNSEEN> = List::default();
    for id in cards {
        sorted.push(id);
    }
    sorted.sort_unstable();
    write_cards(sorted.iter().map(|&id| number(id)), room, out);
}

impl Learn for Duel {
    type Rules = Rules;
    const SEATS: usize = 2;

    fn settings() -> Settings {
        Settings::default()
    }

    fn guide(rules: &Rules) -> Guide {
        let lib = rules.lib;
        let mut actions = Vec::with_capacity(MOVES);
        for card in 0..HAND {
            for target in 0..TARGETS {
                for place in 0..PLACES {
                    let at = target_name(target);
                    actions.push(format!("play card {card} at {at}, {place} from the end"));
                }
            }
        }
        // Heroes come first, then the line.
        let fighter = |side: &str, i: usize| match i {
            0 => format!("{side} hero"),
            _ => format!("{side} unit {}", i - 1),
        };
        for from in 0..BLOWS {
            for to in 0..BLOWS {
                let (from, to) = (fighter("my", from), fighter("their", to));
                actions.push(format!("{from} attacks {to}"));
            }
        }
        actions.extend((0..TARGETS).map(|i| format!("hero power at {}", target_name(i))));
        actions.extend((0..3).map(|i| format!("pick {i}")));
        actions.extend((0..TARGETS).map(|i| format!("aim at {}", target_name(i))));
        actions.extend((0..1 << OPENING).map(|mask: u32| {
            let kept: Vec<_> = (0..OPENING).filter(|i| mask >> i & 1 == 1).collect();
            format!("keep {kept:?}")
        }));
        actions.push("end turn".into());

        let traits = traits();
        let mut features = vec![0.; traits.len() * (lib.cards.len() + 2)];
        for (i, row) in features.chunks_mut(traits.len()).enumerate() {
            match i.checked_sub(FIRST as usize) {
                Some(id) => printed(lib, &lib.cards[id], &mut Row::new(row)),
                None => row[KINDS.len()] = f32::from(i == DOWN as usize),
            }
        }
        let names = ["empty", "face down"].map(String::from).into_iter();
        Guide {
            numbers: vec![
                ("phase", 3),
                ("turn", 2),
                ("me", SIDE),
                ("them", SIDE),
                ("my_board", BOARD * UNIT),
                ("their_board", BOARD * UNIT),
                // In hand, price, affordable, discount, known to the enemy.
                ("my_hand", HAND * 5),
                // Held, seen by both, found in private, copied from my cards.
                ("their_hand", HAND * 4),
                // What each choice on offer would do, or the one being aimed.
                ("offer", 3 * GIST.len()),
            ],
            cards: vec![
                ("my_power", 1),
                ("their_power", 1),
                ("my_weapon", 1),
                ("their_weapon", 1),
                ("my_board", BOARD),
                ("their_board", BOARD),
                // Extra text given to units, up to two each.
                ("my_charms", 2 * BOARD),
                ("their_charms", 2 * BOARD),
                ("my_hand", HAND),
                ("their_hand", HAND),
                ("my_secrets", SECRETS),
                ("their_secrets", SECRETS),
                ("offer", 3),
                // Both lists are public. Where each card went is not.
                ("my_deck", DECK),
                ("their_unseen", UNSEEN),
            ],
            actions,
            names: names
                .chain(lib.cards.iter().map(|c| c.name.clone()))
                .collect(),
            traits,
            features,
        }
    }

    fn deal(rules: &Rules, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let decks = [(); 2].map(|()| rules.decks.choose(&mut rng).expect("a deck"));
        Self::with(rules.lib, decks, rng.random_range(0..2), rng.random())
    }

    fn number(&self, action: Action) -> usize {
        let seat = self.side;
        let blow = |who: Who| match self.spot(seat, Some(who)) {
            1 | 2 => 0,
            i => 1 + (i - 3) % BOARD,
        };
        match action {
            Action::Play(i, to, at) => {
                // Counted from the end, so that the usual place is always zero.
                let place = self.player(seat).board.len() - usize::from(at);
                let aim = usize::from(i) * TARGETS + self.spot(seat, to);
                PLAY + aim * PLACES + place
            }
            Action::Attack(from, to) => ATTACK + blow(from) * BLOWS + blow(to),
            Action::Power(to) => POWER + self.spot(seat, to),
            Action::Pick(i) => match &self.offer {
                Offer::Aims(aims, ..) => AIM + self.spot(seat, Some(aims[usize::from(i)])),
                _ => PICK + usize::from(i),
            },
            Action::Keep(mask) => KEEP + usize::from(mask),
            Action::End => END,
        }
    }

    fn observe(&self, seat: usize, out: &mut Row<f32>, cards: &mut Row<i32>) {
        let (me, them) = (seat as u8, 1 - seat as u8);
        let (mine, theirs) = (self.player(me), self.player(them));
        let choosing = self.phase == Phase::Choice && self.side == me;

        out.flag(self.phase == Phase::Opening);
        out.flag(self.phase == Phase::Main);
        out.flag(self.phase == Phase::Choice);
        out.flag(self.side == me);
        put(out, self.turn, 30.);
        self.write_side(me, out);
        self.write_side(them, out);
        self.write_board(me, out);
        self.write_board(them, out);
        for card in mine.hand.iter() {
            let price = self.price(me, card);
            out.put(1.);
            put(out, price, 10.);
            out.flag(price <= mine.mana);
            put(out, card.less, 5.);
            out.flag(card.origin == Origin::Known);
        }
        out.skip((HAND - mine.hand.len()) * 5);
        for card in theirs.hand.iter() {
            out.put(1.);
            out.flag(card.origin == Origin::Known);
            out.flag(matches!(card.origin, Origin::Found(_)));
            out.flag(card.origin == Origin::Copied);
        }
        out.skip((HAND - theirs.hand.len()) * 4);
        let mut offered = 0;
        if choosing {
            let mut show = |effects: &[Effect]| {
                for x in gist(self.lib, effects) {
                    put(out, x, 5.);
                }
                offered += 1;
            };
            match &self.offer {
                Offer::Modes(modes, _) => modes.iter().for_each(|m| show(&m.effects)),
                Offer::Aims(_, effects, _) => show(effects),
                Offer::None | Offer::Cards(..) | Offer::Deck(_) => (),
            }
        }
        out.skip((3 - offered) * GIST.len());

        for p in [mine, theirs] {
            cards.put(number(p.power));
        }
        for p in [mine, theirs] {
            cards.put(if p.armed() { number(p.weapon.def) } else { 0 });
        }
        for p in [mine, theirs] {
            write_cards(p.board.iter().map(|u| number(u.def)), BOARD, cards);
        }
        for p in [mine, theirs] {
            for u in p.board.iter() {
                write_cards(u.charms.iter().map(|&id| number(id)), 2, cards);
            }
            cards.skip(2 * (BOARD - p.board.len()));
        }
        write_cards(mine.hand.iter().map(|c| number(c.def)), HAND, cards);
        let seen = |c: &Card| match c.origin {
            Origin::Known => number(c.def),
            _ => DOWN,
        };
        write_cards(theirs.hand.iter().map(seen), HAND, cards);
        write_cards(mine.secrets.iter().map(|c| number(c.def)), SECRETS, cards);
        write_cards(theirs.secrets.iter().map(|_| DOWN), SECRETS, cards);
        match &self.offer {
            Offer::Cards(offer, _) | Offer::Deck(offer) if choosing => {
                write_cards(offer.iter().map(|&id| number(id)), 3, cards);
            }
            _ => cards.skip(3),
        }
        write_pile(mine.deck.iter().copied(), DECK, cards);
        let held = theirs.hand.iter().chain(theirs.secrets.iter());
        let held = held.filter(|c| c.origin == Origin::Deck).map(|c| c.def);
        write_pile(theirs.deck.iter().copied().chain(held), UNSEEN, cards);
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Pick {
    /// One of the library's own, by its id.
    Listed(String),
    /// Any cards of a card file, by the ids in it.
    Own { hero: String, cards: Vec<String> },
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Choices {
    /// A file of real cards to use instead of the original set.
    cards: Option<PathBuf>,
    /// Decks to deal from. All of them unless stated.
    decks: Vec<Pick>,
}

/// The cards of a file. Read once, because many batches may share it and a
/// position holds on to its library for good.
fn library(path: &Path) -> Result<&'static Imported> {
    static FILES: Mutex<Option<HashMap<PathBuf, &'static Imported>>> = Mutex::new(None);
    let path = path
        .canonicalize()
        .with_context(|| format!("{}", path.display()))?;
    let mut files = FILES.lock().unwrap_or_else(|e| e.into_inner());
    let files = files.get_or_insert_default();
    if let Some(file) = files.get(&path) {
        return Ok(file);
    }
    let file: &_ = Box::leak(Box::new(import::import(&std::fs::read_to_string(&path)?)?));
    files.insert(path, file);
    Ok(file)
}

fn rules(settings: Value) -> Result<Rules> {
    let choices: Choices = serde_json::from_value(settings)?;
    let file = choices.cards.as_deref().map(library).transpose()?;
    let lib = file.map_or_else(Library::standard, |f| &f.library);
    let mut decks = vec![];
    for pick in choices.decks {
        decks.push(match pick {
            Pick::Listed(key) => {
                let deck = lib.decks.iter().find(|d| d.key == key);
                let deck = deck.with_context(|| {
                    let keys: Vec<_> = lib.decks.iter().map(|d| d.key.as_str()).collect();
                    format!("no deck called {key}, only {}", keys.join(", "))
                })?;
                deck.clone()
            }
            Pick::Own { hero, cards } => {
                let file = file.context("a deck of your own needs a card file")?;
                file.deck("own", &hero, &cards)?
            }
        });
    }
    if decks.is_empty() {
        decks.clone_from(&lib.decks);
    }
    ensure!(
        !decks.is_empty(),
        "the card file has none of the listed decks"
    );
    Ok(Rules { lib, decks })
}

pub(crate) fn batch(settings: Value, options: &Options) -> Result<Box<dyn Games>> {
    Ok(Box::new(Batch::<Duel>::new(rules(settings)?, options)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learn::checks;
    use serde_json::json;

    #[test]
    fn numbers_are_complete_and_leak_nothing() {
        checks::sound::<Duel>(&rules(json!({})).unwrap(), 40);
    }
    #[test]
    fn so_they_are_with_cards_from_a_file() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("cards/test-file.json");
        let cards = ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S10"];
        let deck = json!({"hero": "HUNTER", "cards": cards.repeat(3)});
        let settings = json!({"cards": file, "decks": [deck]});
        checks::sound::<Duel>(&rules(settings).unwrap(), 40);
    }
    #[test]
    fn batches_run() {
        checks::runs::<Duel>(|| rules(json!({"decks": ["claw"]})).unwrap());
    }
    #[test]
    fn columns_hold_what_they_are_called() {
        let rules = rules(json!({})).unwrap();
        let guide = Duel::guide(&rules);
        let mut g = <Duel as Learn>::deal(&rules, 3);
        g.apply(Action::Keep(0b111), &mut ());
        g.apply(Action::Keep(0b1111), &mut ());
        let read = |g: &Duel, seat: u8| {
            let (mut numbers, mut cards) = (vec![0.; 559], vec![0; 174]);
            g.observe(
                seat.into(),
                &mut Row::new(&mut numbers),
                &mut Row::new(&mut cards),
            );
            (numbers, cards)
        };
        let at = |layout: &crate::learn::Layout, name: &str| {
            let i = layout.iter().position(|(n, _)| *n == name).unwrap();
            let start = layout[..i].iter().map(|(_, n)| n).sum::<usize>();
            start..start + layout[i].1
        };
        let held = |g: &Duel, seat| g.player(seat).hand.iter().map(|c| number(c.def)).collect();
        let me = g.side;
        let (numbers, cards) = read(&g, me);
        let mine: Vec<i32> = held(&g, me);
        assert_eq!(cards[at(&guide.cards, "my_hand")][..4], mine);
        // The enemy went second. Everyone knows about their coin.
        let coin = number(g.lib.coin);
        assert_eq!(
            cards[at(&guide.cards, "their_hand")][..6],
            [1, 1, 1, 1, coin, 0]
        );
        assert_eq!(numbers[at(&guide.numbers, "me")][..4], [1., 0., 0.1, 0.1]);
        // 26 in the deck, and the four in hand that nobody has seen.
        let unseen = &cards[at(&guide.cards, "their_unseen")];
        assert_eq!(unseen.iter().filter(|c| **c > 0).count(), 30);
        // The same table from the other side.
        let (_, cards) = read(&g, 1 - me);
        let theirs: Vec<i32> = held(&g, 1 - me);
        assert_eq!(cards[at(&guide.cards, "my_hand")][..5], theirs);
        assert_eq!(cards[at(&guide.cards, "their_hand")][..5], [1, 1, 1, 1, 0]);
    }
    #[test]
    fn features_tell_the_cards_apart() {
        let rules = rules(json!({})).unwrap();
        let guide = Duel::guide(&rules);
        let at = |name: &str| guide.traits.iter().position(|t| t == name).unwrap();
        for (i, card) in rules.lib.cards.iter().enumerate() {
            let row = &guide.features[(i + 2) * guide.traits.len()..][..guide.traits.len()];
            assert_eq!(row[at("cost")], f32::from(card.cost) / 10.);
            assert_eq!(row[at("unit")] == 1., card.kind == Kind::Unit);
            assert_eq!(row[at("guard")] == 1., card.keys.contains(Keys::GUARD));
        }
    }
}
