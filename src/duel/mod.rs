//! A two-player card battler. Position, rules and card data are separate:
//! `cards` defines what a card says, `rules` resolves it, `brain` plays it and
//! `table` runs a match between a person and the computer.
#[cfg(not(target_arch = "wasm32"))]
mod arena;
mod brain;
mod cards;
#[cfg(not(target_arch = "wasm32"))]
pub mod lab;
mod list;
mod rules;
pub mod table;
#[cfg(test)]
mod tests;
mod text;
#[cfg(target_arch = "wasm32")]
mod web;

use cards::{Amount, Aura, CardId, Effect, Filter, Group, Keys, Kind, Library, Measure, Mode};
use list::List;
use rand::{RngCore, seq::SliceRandom};
use serde::{Serialize, Serializer};

pub const BOARD: usize = 7;
pub const HAND: usize = 10;
pub const HEALTH: i16 = 30;
pub const CRYSTALS: u8 = 10;
/// A match this long is a draw. Fatigue ends nearly all of them far sooner.
pub const TURNS: u16 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    Hero(u8),
    Unit(u16),
}
impl Default for Who {
    fn default() -> Self {
        Self::Hero(0)
    }
}
impl Serialize for Who {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Hero(seat) => s.collect_str(&format_args!("h{seat}")),
            Self::Unit(uid) => s.collect_str(&format_args!("u{uid}")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Opening hand. Bit i keeps card i, and the rest are replaced.
    Keep(u8),
    Play(u8, Option<Who>),
    Attack(u16, Who),
    Power(Option<Who>),
    /// Answer a pending choice.
    Pick(u8),
    End,
}

/// What an opponent can know about a card in hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Origin {
    #[default]
    Deck,
    /// Seen by both players on its way to the hand.
    Known,
    /// Picked in private from this discover pool.
    Found(u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub def: CardId,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Unit {
    pub uid: u16,
    pub def: CardId,
    /// Lasting attack. See `Duel::power` for the number on the board.
    pub attack: i16,
    /// Extra attack until the end of the turn.
    pub fleeting: i16,
    pub health: i16,
    pub max: i16,
    pub keys: Keys,
    pub swings: u8,
    pub fresh: bool,
    pub frozen: bool,
    pub silent: bool,
    doomed: bool,
}
impl Unit {
    fn alive(&self) -> bool {
        self.health > 0 && !self.doomed
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub deck_index: u8,
    pub power: CardId,
    pub health: i16,
    pub armor: i16,
    pub mana: u8,
    pub crystals: u8,
    pub fatigue: i16,
    pub spells: u8,
    pub powered: bool,
    pub board: List<Unit, BOARD>,
    pub hand: List<Card, HAND>,
    /// The next card is the last one.
    pub deck: List<CardId, { cards::DECK }>,
}
impl Player {
    pub fn effective(&self) -> i16 {
        self.health + self.armor
    }
    fn walls(&self) -> bool {
        self.board
            .iter()
            .any(|u| u.keys.contains(Keys::GUARD) && !u.keys.contains(Keys::STEALTH))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Opening,
    Main,
    /// Waiting for `Action::Pick`.
    Choice,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Open,
    Won(u8),
    Draw,
}

/// One card or trigger that has started resolving. Effects run in order, and a
/// player's choice can suspend the queue between any two of them.
#[derive(Clone, Copy, Debug, Default)]
struct Task {
    effects: &'static [Effect],
    next: u8,
    times: u8,
    seat: u8,
    this: u16,
    it: u16,
    picked: Option<Who>,
}

#[derive(Clone, Copy, Debug, Default)]
enum Offer {
    #[default]
    None,
    Cards(List<CardId, 3>, u8),
    Modes(&'static [Mode], Task),
}

/// SplitMix64. Eight bytes of state keep a position cheap to copy.
#[derive(Clone, Copy, Debug)]
struct Dice(u64);
impl RngCore for Dice {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }
    fn fill_bytes(&mut self, dst: &mut [u8]) {
        for chunk in dst.chunks_mut(8) {
            let bytes = self.next_u64().to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
    }
}

/// A complete position, including both hands. Show players a `table` view.
#[derive(Clone, Copy, Debug)]
pub struct Duel {
    pub lib: &'static Library,
    pub players: [Player; 2],
    pub turn: u16,
    /// Whose turn it is, or who is choosing an opening hand.
    pub side: u8,
    pub phase: Phase,
    pub outcome: Outcome,
    ending: bool,
    offer: Offer,
    tasks: List<Task, 32>,
    dice: Dice,
    next: u16,
}

impl Duel {
    pub fn new(lib: &'static Library, decks: [usize; 2], first: u8, seed: u64) -> Self {
        let mut dice = Dice(seed);
        let players = [0, 1].map(|seat: u8| {
            let index = decks[usize::from(seat)];
            let mut cards = lib.decks[index].cards.clone();
            cards.shuffle(&mut dice);
            let mut deck = List::default();
            for card in cards {
                deck.push(card);
            }
            let mut hand = List::default();
            for _ in 0..if seat == first { 3 } else { 4 } {
                hand.push(Card {
                    def: deck.pop().unwrap(),
                    origin: Origin::Deck,
                });
            }
            Player {
                deck_index: index as u8,
                power: lib.decks[index].power,
                health: HEALTH,
                armor: 0,
                mana: 0,
                crystals: 0,
                fatigue: 0,
                spells: 0,
                powered: false,
                board: List::default(),
                hand,
                deck,
            }
        });
        Self {
            lib,
            players,
            turn: 0,
            side: first,
            phase: Phase::Opening,
            outcome: Outcome::Open,
            ending: false,
            offer: Offer::None,
            tasks: List::default(),
            dice,
            next: 0,
        }
    }

    fn player(&self, seat: u8) -> &Player {
        &self.players[usize::from(seat)]
    }
    fn player_mut(&mut self, seat: u8) -> &mut Player {
        &mut self.players[usize::from(seat)]
    }

    /// The owner and board slot of a unit still in play.
    pub fn find(&self, uid: u16) -> Option<(u8, usize)> {
        [0, 1].into_iter().find_map(|seat| {
            let slot = self.player(seat).board.iter().position(|u| u.uid == uid)?;
            Some((seat, slot))
        })
    }
    pub fn unit(&self, uid: u16) -> Option<&Unit> {
        let (seat, slot) = self.find(uid)?;
        Some(&self.player(seat).board[slot])
    }
    fn unit_mut(&mut self, uid: u16) -> Option<&mut Unit> {
        let (seat, slot) = self.find(uid)?;
        Some(&mut self.player_mut(seat).board[slot])
    }

    /// Attack including temporary bonuses and other units' auras.
    pub fn power(&self, seat: u8, slot: usize) -> i16 {
        let board = &self.player(seat).board;
        let unit = &board[slot];
        let mut n = unit.attack + unit.fleeting;
        for (i, other) in board.iter().enumerate() {
            if i != slot
                && !other.silent
                && let Some(Aura::Attack {
                    n: extra,
                    tribe,
                    neighbors,
                }) = self.lib[other.def].aura
                && (!neighbors || i.abs_diff(slot) == 1)
                && (tribe.is_none() || tribe == self.lib[unit.def].tribe)
            {
                n += extra;
            }
        }
        n.max(0)
    }

    pub fn cost(&self, seat: u8, def: CardId) -> u8 {
        let card = &self.lib[def];
        let mut less = self.amount(card.cheaper, seat, 0).max(0) as u8;
        for u in self.player(seat).board.iter().filter(|u| !u.silent) {
            if let Some(Aura::Cheaper { n, kind }) = self.lib[u.def].aura
                && kind == card.kind
            {
                less += n;
            }
        }
        card.cost.saturating_sub(less)
    }

    /// Every hero and living unit, starting with the given side.
    fn everyone(&self, seat: u8) -> impl Iterator<Item = Who> + '_ {
        [seat, 1 - seat].into_iter().flat_map(|s| {
            let board = self.player(s).board.iter().filter(|u| u.alive());
            std::iter::once(Who::Hero(s)).chain(board.map(|u| Who::Unit(u.uid)))
        })
    }

    fn fits(&self, f: Filter, seat: u8, this: u16, who: Who) -> bool {
        let (owner, slot) = match who {
            Who::Hero(s) => (s, None),
            Who::Unit(uid) => match self.find(uid) {
                Some((s, slot)) => (s, Some(slot)),
                None => return false,
            },
        };
        let ours = owner == seat;
        let other = who != Who::Unit(this);
        let Some(slot) = slot else {
            let plain = f.tribe.is_none() && f.min_attack.is_none() && f.max_attack.is_none();
            return plain
                && (!f.damaged || self.player(owner).health < HEALTH)
                && match f.group {
                    Group::Characters => true,
                    Group::Enemies => !ours,
                    Group::Allies => ours,
                    _ => false,
                };
        };
        let unit = &self.player(owner).board[slot];
        (match f.group {
            Group::Characters | Group::Units => true,
            Group::OtherUnits => other,
            Group::Enemies | Group::EnemyUnits => !ours,
            Group::Allies | Group::AllyUnits => ours,
            Group::OtherAllyUnits => ours && other,
        }) && (f.tribe.is_none() || self.lib[unit.def].tribe == f.tribe)
            && (!f.damaged || unit.health < unit.max)
            && f.min_attack.is_none_or(|n| self.power(owner, slot) >= n)
            && f.max_attack.is_none_or(|n| self.power(owner, slot) <= n)
    }

    /// Legal picks for a card or power. Hidden enemies cannot be aimed at.
    fn aims(&self, seat: u8, f: Filter) -> impl Iterator<Item = Who> + '_ {
        self.everyone(seat).filter(move |&who| {
            self.fits(f, seat, 0, who)
                && !matches!(who, Who::Unit(uid) if self.find(uid).is_some_and(|(s, i)| {
                    s != seat && self.player(s).board[i].keys.contains(Keys::STEALTH)
                }))
        })
    }

    fn amount(&self, n: Amount, seat: u8, this: u16) -> i16 {
        match n {
            Amount::Fixed(n) => n,
            Amount::Each { each } => self
                .everyone(seat)
                .filter(|&who| self.fits(each, seat, this, who))
                .count() as i16,
            Amount::Of(Measure::Hand) => self.player(seat).hand.len() as i16,
            Amount::Of(Measure::EnemyHand) => self.player(1 - seat).hand.len() as i16,
            Amount::Of(Measure::Spells) => i16::from(self.player(seat).spells),
        }
    }

    fn ready(&self, seat: u8, slot: usize) -> bool {
        let u = &self.player(seat).board[slot];
        !u.frozen
            && !u.keys.contains(Keys::ROOTED)
            && u.swings < 1 + u8::from(u.keys.contains(Keys::FLURRY))
            && (!u.fresh || u.keys.intersects(Keys::RUSH | Keys::CHARGE))
            && self.power(seat, slot) > 0
    }

    pub fn actor(&self) -> Option<u8> {
        (self.phase != Phase::Over).then_some(self.side)
    }

    /// Every legal action. A position that is not over always has at least one.
    pub fn actions(&self, out: &mut Vec<Action>) {
        let seat = self.side;
        let (me, foe) = (self.player(seat), self.player(1 - seat));
        match self.phase {
            Phase::Over => return,
            Phase::Opening => return out.extend((0..1 << me.hand.len()).rev().map(Action::Keep)),
            Phase::Choice => {
                let n = match &self.offer {
                    Offer::None => 0,
                    Offer::Cards(cards, _) => cards.len(),
                    Offer::Modes(modes, _) => modes.len(),
                };
                return out.extend((0..n as u8).map(Action::Pick));
            }
            Phase::Main => (),
        }
        for (i, card) in me.hand.iter().enumerate() {
            let def = &self.lib[card.def];
            if self.cost(seat, card.def) > me.mana || (def.kind == Kind::Unit && me.board.full()) {
                continue;
            }
            let i = i as u8;
            let before = out.len();
            if let Some(aim) = def.aim {
                out.extend(self.aims(seat, aim).map(|who| Action::Play(i, Some(who))));
            }
            // A unit can still enter play when its effect has nothing to hit.
            if out.len() == before && (def.aim.is_none() || def.kind == Kind::Unit) {
                out.push(Action::Play(i, None));
            }
        }
        let power = &self.lib[me.power];
        if !me.powered && me.mana >= power.cost {
            match power.aim {
                Some(aim) => out.extend(self.aims(seat, aim).map(|who| Action::Power(Some(who)))),
                None => out.push(Action::Power(None)),
            }
        }
        let walls = foe.walls();
        for (slot, unit) in me.board.iter().enumerate() {
            if !self.ready(seat, slot) {
                continue;
            }
            for t in foe.board.iter() {
                if !t.keys.contains(Keys::STEALTH) && (!walls || t.keys.contains(Keys::GUARD)) {
                    out.push(Action::Attack(unit.uid, Who::Unit(t.uid)));
                }
            }
            if !walls && (!unit.fresh || unit.keys.contains(Keys::CHARGE)) {
                out.push(Action::Attack(unit.uid, Who::Hero(1 - seat)));
            }
        }
        out.push(Action::End);
    }
}
