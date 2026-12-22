//! Deep Dive, a descent through a sunken ship with a deck that grows on the way.
//! You go down one room at a time. The crab lives at the bottom, and every
//! creature in between listens to it: before each of your turns it picks what
//! they are going to do, and you see it before you play your cards.
//!
//! A run is one flat value, like a duel. The luck between fights follows from
//! the seed and the place, so two divers with one seed meet the same rooms.
pub mod brain;
pub mod cards;
mod fight;
#[cfg(not(target_arch = "wasm32"))]
pub mod lab;
mod map;
pub mod table;
#[cfg(test)]
mod tests;
pub mod text;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod weigh;

use crate::{dice::Dice, list::List};
use cards::*;
use rand::{Rng, seq::SliceRandom};
use serde::{Deserialize, Serialize};

pub const DEPTHS: u8 = 3;
pub const ROWS: usize = 7;
pub const COLS: usize = 4;
pub const FOES: usize = 5;
pub const MOVES: usize = 6;
pub const HAND: usize = 10;
pub const DECK: usize = 64;
pub const PILE: usize = 96;
pub const FINDS: usize = 32;
/// Kinds of powers that can be at work at once.
const KEEPS: usize = 24;
/// Nothing chosen.
pub const NONE: u8 = u8::MAX;
const GUARD_CAP: i16 = 999;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub def: u8,
    pub sharp: bool,
}

/// A card in a fight. `id` tells copies apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub id: u8,
    pub def: u8,
    pub sharp: bool,
    pub free: bool,
    pub grown: i8,
    pub plays: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub health: i16,
    pub limit: i16,
    pub guard: i16,
    pub status: [i8; STATUSES],
}
impl Body {
    fn new(health: i16) -> Self {
        Self {
            health,
            limit: health,
            ..Self::default()
        }
    }
    pub fn has(&self, s: Status) -> i16 {
        self.status[s as usize].into()
    }
    fn set(&mut self, s: Status, n: i16) {
        // Might and grip can go below zero, nothing else can.
        let low = if matches!(s, Status::Might | Status::Grip | Status::Rush) {
            -99
        } else {
            0
        };
        self.status[s as usize] = n.clamp(low, 99) as i8;
    }
    fn change(&mut self, s: Status, n: i16) {
        self.set(s, self.has(s) + n);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Foe {
    pub id: u8,
    pub def: u8,
    pub body: Body,
    /// The move the crab picked for it.
    pub plan: u8,
    /// Turns until each move is ready again.
    pub rests: [u8; MOVES],
    /// Moves it can use only once and has.
    pub used: u8,
}
impl Default for Foe {
    fn default() -> Self {
        Self {
            id: 0,
            def: 0,
            body: Body::default(),
            plan: NONE,
            rests: [0; MOVES],
            used: 0,
        }
    }
}

/// A power at work, and how often it was played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keep {
    pub item: Item,
    pub n: u8,
    /// Moments counted for `every`, and whether `first` is used up this turn.
    pub count: u8,
    pub done: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub count: u8,
    pub done: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Fight {
    pub rank: Rank,
    pub turn: u8,
    pub air: i8,
    pub foes: List<Foe, FOES>,
    pub hand: List<Held, HAND>,
    /// The next card is the last one. The order is hidden from both sides.
    pub draw: List<Held, PILE>,
    pub discard: List<Held, PILE>,
    pub sunk: List<Held, PILE>,
    pub keeps: List<Keep, KEEPS>,
    /// The same for each find, in the order you found them.
    pub tallies: [Tally; FINDS],
    /// Cards played this turn, and attacks among them.
    pub played: u8,
    pub attacks: u8,
    /// Health you had when the fight began.
    pub before: i16,
    next: u8,
    /// Triggers that set off triggers.
    nested: u8,
}
impl Default for Fight {
    fn default() -> Self {
        Self {
            rank: Rank::Easy,
            turn: 0,
            air: 0,
            foes: List::default(),
            hand: List::default(),
            draw: List::default(),
            discard: List::default(),
            sunk: List::default(),
            keeps: List::default(),
            tallies: [Tally::default(); FINDS],
            played: 0,
            attacks: 0,
            before: 0,
            next: 0,
            nested: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Site {
    #[default]
    None,
    Fight,
    Brute,
    /// An air pocket. Rest, or sharpen a card.
    Pocket,
    Trader,
    /// The crab sticks its head in and offers something.
    Deal,
    /// A chest with a find.
    Chest,
    Guardian,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ware {
    Card(Item),
    Find(u8),
}
impl Default for Ware {
    fn default() -> Self {
        Self::Find(0)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stock {
    pub ware: Ware,
    pub price: i16,
    pub sold: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Pick the next room.
    Map,
    /// The crab picks what the creature at this place will do.
    Plan(u8),
    Turn,
    /// Pick cards from your hand, so many more.
    Pick(Pick, u8),
    /// A card for your deck.
    Loot,
    /// One of the guardian's finds.
    Grand,
    Pocket,
    Trader,
    Deal(u8),
    /// A deal wants a card from your deck.
    Deck(Term),
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Go(u8),
    Plan(u8),
    Play {
        card: u8,
        /// The place of the enemy it is aimed at.
        #[serde(default = "nobody")]
        at: u8,
    },
    /// A card in your hand that something asked for.
    Pick(u8),
    /// Pick no more cards than you have.
    End,
    Take(u8),
    Skip,
    Rest,
    /// A card of your deck: sharpen it in an air pocket, or let the trader have it.
    Card(u8),
    Buy(u8),
    Leave,
    Choose(u8),
}
fn nobody() -> u8 {
    NONE
}

/// Something the page can show. `on` is 0 for you, else the id of a creature.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum Event {
    Enter {
        site: Site,
    },
    Turn {
        turn: u8,
    },
    /// You have been down here for too long.
    Pressure,
    Plan {
        on: u8,
        plan: u8,
    },
    Play {
        card: u8,
        id: u8,
        at: u8,
    },
    Act {
        on: u8,
        plan: u8,
    },
    /// `lost` got through, `kept` was caught by guard.
    Hit {
        from: u8,
        on: u8,
        lost: i16,
        kept: i16,
    },
    Slip {
        on: u8,
    },
    Ache {
        on: u8,
        lost: i16,
        status: Option<Status>,
    },
    Heal {
        on: u8,
        n: i16,
    },
    Guard {
        on: u8,
        n: i16,
    },
    Status {
        on: u8,
        status: Status,
        n: i16,
    },
    Air {
        n: i16,
    },
    Drawn {
        id: u8,
    },
    Shuffle,
    Discard {
        id: u8,
    },
    Sink {
        id: u8,
        card: u8,
    },
    Tuck {
        id: u8,
    },
    Added {
        id: u8,
        card: u8,
        to: Pile,
    },
    Sharpen {
        id: u8,
    },
    Fall {
        on: u8,
    },
    Join {
        on: u8,
    },
    Power {
        card: u8,
    },
    Find {
        find: u8,
    },
    Won {
        rank: Rank,
    },
    Pearls {
        n: i16,
    },
    Grown {
        n: i16,
    },
    /// A find did something in a fight.
    Stir {
        find: u8,
    },
    Keep {
        card: u8,
    },
    /// A card came into your deck, left it or got better.
    Gained {
        card: u8,
        sharp: bool,
    },
    Lost {
        card: u8,
    },
    Better {
        card: u8,
    },
    Rescue {
        n: i16,
    },
    Down {
        depth: u8,
    },
}

/// Where events go. Searching throws them away.
pub trait Log {
    fn note(&mut self, event: impl FnOnce() -> Event);
}
impl Log for () {
    fn note(&mut self, _: impl FnOnce() -> Event) {}
}
impl Log for Vec<Event> {
    fn note(&mut self, event: impl FnOnce() -> Event) {
        self.push(event());
    }
}

pub(crate) fn mix(mut x: u64) -> u64 {
    x = (x ^ x >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ x >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ x >> 31
}
mod purpose {
    pub const MAP: u64 = 1;
    pub const FIGHT: u64 = 2;
    pub const LOOT: u64 = 3;
    pub const GRAND: u64 = 4;
    pub const STALL: u64 = 5;
    pub const DEAL: u64 = 6;
    pub const FIND: u64 = 7;
}

#[derive(Clone, Copy, Debug)]
pub struct Dive {
    pub lib: &'static Library,
    seed: u64,
    /// The luck of the current fight.
    dice: Dice,
    pub phase: Phase,
    pub depth: u8,
    /// Rooms gone down at this depth. The next choice is a room in this row.
    pub row: u8,
    pub col: u8,
    /// Rooms seen in the whole run.
    pub rooms: u8,
    pub map: [[Site; COLS]; ROWS],
    /// Which columns of the next row each room leads to, one bit each.
    pub ways: [[u8; COLS]; ROWS],
    pub you: Body,
    pub pearls: i16,
    pub deck: List<Item, DECK>,
    pub finds: List<u8, FINDS>,
    /// The lifebuoy has been used.
    pub rescued: bool,
    pub fight: Fight,
    pub loot: List<Item, 5>,
    pub grand: List<u8, 3>,
    pub stock: List<Stock, 9>,
    /// What the trader wants for taking a card.
    pub fee: i16,
    /// A bit for each deal the crab has made.
    seen: u32,
    /// Luck used up outside of fights in this room.
    rolls: u8,
    /// Terms of a deal still to settle.
    owed: List<Owed, 4>,
}
#[derive(Clone, Copy, Debug)]
struct Owed(Term);
impl Default for Owed {
    fn default() -> Self {
        Self(Term::Pearls(0))
    }
}

const FEE: i16 = 60;

impl Dive {
    pub fn new(lib: &'static Library, seed: u64) -> Self {
        let mut run = Self {
            lib,
            seed,
            dice: Dice(seed),
            phase: Phase::Map,
            depth: 0,
            row: 0,
            col: 0,
            rooms: 0,
            map: Default::default(),
            ways: Default::default(),
            you: Body::new(lib.health),
            pearls: 80,
            deck: List::default(),
            finds: List::default(),
            rescued: false,
            fight: Fight::default(),
            loot: List::default(),
            grand: List::default(),
            stock: List::default(),
            fee: FEE,
            seen: 0,
            rolls: 0,
            owed: List::default(),
        };
        for &def in &lib.start {
            run.deck.push(Item { def, sharp: false });
        }
        run.chart();
        run
    }

    /// Forget what is still hidden and draw it anew: the order of the cards, the
    /// dice, and everything that has not been seen of the rooms ahead.
    pub fn reseed(&mut self, luck: u64) {
        self.seed = mix(luck ^ 0x5ea);
        self.dice = Dice(mix(luck ^ 0xf00d));
        self.fight.draw.shuffle(&mut self.dice);
    }

    fn luck(&mut self, purpose: u64) -> Dice {
        self.rolls = self.rolls.wrapping_add(1);
        let place = u64::from(self.rooms) << 16 | u64::from(self.rolls) << 8 | purpose;
        Dice(mix(self.seed ^ mix(place + 1)))
    }

    pub fn over(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost)
    }
    pub fn fighting(&self) -> bool {
        matches!(self.phase, Phase::Plan(_) | Phase::Turn | Phase::Pick(..))
    }
    pub fn face(&self, item: Item) -> &'static Face {
        &self.lib.card(item.def).faces[usize::from(item.sharp)]
    }
    fn perk(&self, of: impl Fn(&Perks) -> i16) -> i16 {
        self.finds
            .iter()
            .map(|&f| of(&self.lib.find(f).perks))
            .sum()
    }
    /// Rooms gone through and how many there are, guardians included.
    pub fn progress(&self) -> (u8, u8) {
        (self.rooms, DEPTHS * ROWS as u8)
    }
    pub fn rest_heals(&self) -> i16 {
        (self.you.limit * 3 / 10 + self.perk(|p| p.rest)).min(self.you.limit - self.you.health)
    }
    pub fn may_rest(&self) -> bool {
        !self.finds.iter().any(|&f| self.lib.find(f).perks.restless)
    }
    /// Junk has no better version.
    pub fn sharpens(&self, i: usize) -> bool {
        let item = self.deck[i];
        !item.sharp && self.lib.card(item.def).kind != Kind::Junk
    }

    pub fn actions(&self, out: &mut Vec<Action>) {
        match self.phase {
            Phase::Map => out.extend(self.open().map(|c| Action::Go(c as u8))),
            Phase::Plan(i) => {
                let foe = &self.fight.foes[usize::from(i)];
                out.extend(self.plans(foe).map(|m| Action::Plan(m as u8)));
            }
            Phase::Turn => self.plays(out),
            Phase::Pick(what, _) => {
                let hand = 0..self.fight.hand.len();
                let fits = hand.filter(|&i| self.pickable(what, i));
                out.extend(fits.map(|i| Action::Pick(i as u8)));
            }
            Phase::Loot => {
                out.extend((0..self.loot.len()).map(|i| Action::Take(i as u8)));
                out.push(Action::Skip);
            }
            Phase::Grand => out.extend((0..self.grand.len()).map(|i| Action::Take(i as u8))),
            Phase::Pocket => {
                if self.may_rest() {
                    out.push(Action::Rest);
                }
                let deck = 0..self.deck.len();
                out.extend(
                    deck.filter(|&i| self.sharpens(i))
                        .map(|i| Action::Card(i as u8)),
                );
                out.push(Action::Leave);
            }
            Phase::Trader => {
                for (i, s) in self.stock.iter().enumerate() {
                    if !s.sold && s.price <= self.pearls && self.fits(s.ware) {
                        out.push(Action::Buy(i as u8));
                    }
                }
                if self.fee > 0 && self.fee <= self.pearls && self.deck.len() > 1 {
                    out.extend((0..self.deck.len()).map(|i| Action::Card(i as u8)));
                }
                out.push(Action::Leave);
            }
            Phase::Deal(d) => {
                let deal = &self.lib.deals[usize::from(d)];
                let offers = deal.offers.iter().enumerate();
                let fair = offers.filter(|(_, o)| o.terms.iter().all(|&t| self.affords(t)));
                out.extend(fair.map(|(i, _)| Action::Choose(i as u8)));
            }
            Phase::Deck(term) => {
                let deck = 0..self.deck.len();
                let fits = deck.filter(|&i| term != Term::Sharpen || self.sharpens(i));
                out.extend(fits.map(|i| Action::Card(i as u8)));
            }
            Phase::Won | Phase::Lost => {}
        }
    }
    fn fits(&self, ware: Ware) -> bool {
        match ware {
            Ware::Card(_) => !self.deck.full(),
            Ware::Find(_) => !self.finds.full(),
        }
    }
    fn affords(&self, term: Term) -> bool {
        match term {
            Term::Health(n) => self.you.health + n > 0,
            Term::Limit(n) => self.you.limit + n > 0,
            Term::Pearls(n) => self.pearls + n >= 0,
            Term::Drop => self.deck.len() > 1,
            Term::Sharpen | Term::Lucky(_) => (0..self.deck.len()).any(|i| self.sharpens(i)),
            Term::Twin | Term::Card(_) | Term::Ballast(_) => !self.deck.full(),
            Term::Find => !self.finds.full(),
        }
    }
    pub fn legal(&self, action: Action) -> bool {
        let mut all = vec![];
        self.actions(&mut all);
        all.contains(&action)
    }

    pub fn apply(&mut self, action: Action, log: &mut impl Log) {
        match (self.phase, action) {
            (Phase::Map, Action::Go(col)) => self.enter(col, log),
            (Phase::Plan(i), Action::Plan(m)) => self.plan(i, m, log),
            (Phase::Turn, Action::Play { card, at }) => self.play(card, at, log),
            (Phase::Turn, Action::End) => self.end_turn(log),
            (Phase::Pick(what, n), Action::Pick(i)) => self.pick(what, n, i, log),
            (Phase::Loot, Action::Take(i)) => {
                let item = self.loot[usize::from(i)];
                self.gain(item, log);
                self.ascend(log);
            }
            (Phase::Loot, _) => self.ascend(log),
            (Phase::Grand, Action::Take(i)) => {
                let find = self.grand[usize::from(i)];
                self.own(find, log);
                self.descend(log);
            }
            (Phase::Pocket, Action::Rest) => {
                let n = self.rest_heals();
                self.heal(n, log);
                self.phase = Phase::Map;
            }
            (Phase::Pocket, Action::Card(i)) => {
                self.better(i, log);
                self.phase = Phase::Map;
            }
            (Phase::Trader, Action::Buy(i)) => {
                let s = &mut self.stock[usize::from(i)];
                s.sold = true;
                let (ware, price) = (s.ware, s.price);
                self.pay(-price, log);
                match ware {
                    Ware::Card(item) => self.gain(item, log),
                    Ware::Find(f) => self.own(f, log),
                }
            }
            (Phase::Trader, Action::Card(i)) => {
                self.pay(-self.fee, log);
                self.fee = 0;
                self.toss(i, log);
            }
            (Phase::Pocket | Phase::Trader, _) => self.phase = Phase::Map,
            (Phase::Deal(d), Action::Choose(i)) => {
                let offer = &self.lib.deals[usize::from(d)].offers[usize::from(i)];
                self.owed.clear();
                for &term in &offer.terms {
                    self.owed.push(Owed(term));
                }
                self.settle(log);
            }
            (Phase::Deck(term), Action::Card(i)) => {
                match term {
                    Term::Drop => self.toss(i, log),
                    Term::Twin => {
                        let item = self.deck[usize::from(i)];
                        self.gain(item, log);
                    }
                    _ => self.better(i, log),
                }
                self.settle(log);
            }
            _ => debug_assert!(false, "{action:?} in {:?}", self.phase),
        }
    }

    fn enter(&mut self, col: u8, log: &mut impl Log) {
        let site = self.map[usize::from(self.row)][usize::from(col)];
        self.col = col;
        self.row += 1;
        self.rooms += 1;
        self.rolls = 0;
        log.note(|| Event::Enter { site });
        match site {
            Site::Fight => {
                let rank = if self.row <= 2 {
                    Rank::Easy
                } else {
                    Rank::Fight
                };
                self.meet(rank, log);
            }
            Site::Brute => self.meet(Rank::Brute, log),
            Site::Guardian => self.meet(Rank::Guardian, log),
            Site::Pocket => self.phase = Phase::Pocket,
            Site::Trader => self.trade(),
            Site::Deal => self.haggle(),
            Site::Chest => {
                self.stumble(log);
                self.phase = Phase::Map;
            }
            Site::None => debug_assert!(false, "no room there"),
        }
    }

    // ── Belongings ──────────────────────────────────────────────
    fn heal(&mut self, n: i16, log: &mut impl Log) {
        let n = n.min(self.you.limit - self.you.health);
        if n > 0 {
            self.you.health += n;
            log.note(|| Event::Heal { on: 0, n });
        }
    }
    fn pay(&mut self, n: i16, log: &mut impl Log) {
        self.pearls = (self.pearls + n).max(0);
        log.note(|| Event::Pearls { n });
    }
    fn gain(&mut self, item: Item, log: &mut impl Log) {
        if self.deck.push(item) {
            log.note(|| Event::Gained {
                card: item.def,
                sharp: item.sharp,
            });
        }
    }
    fn toss(&mut self, i: u8, log: &mut impl Log) {
        let item = self.deck.remove(i.into());
        log.note(|| Event::Lost { card: item.def });
    }
    fn better(&mut self, i: u8, log: &mut impl Log) {
        let item = &mut self.deck[usize::from(i)];
        item.sharp = true;
        let card = item.def;
        log.note(|| Event::Better { card });
    }
    fn grow(&mut self, n: i16, log: &mut impl Log) {
        self.you.limit = (self.you.limit + n).max(1);
        self.you.health = (self.you.health + n.max(0)).min(self.you.limit);
        log.note(|| Event::Grown { n });
    }
    fn own(&mut self, find: u8, log: &mut impl Log) {
        if !self.finds.push(find) {
            return;
        }
        log.note(|| Event::Find { find });
        let health = self.lib.find(find).perks.health;
        if health != 0 {
            self.grow(health, log);
        }
    }
    /// A find that you do not have yet.
    fn dig(&mut self, grand: bool, dice: &mut Dice, not: &[u8]) -> Option<u8> {
        let roll = dice.random_range(0..100);
        let rarity = match roll {
            0..50 => Rarity::Common,
            50..83 => Rarity::Uncommon,
            _ => Rarity::Rare,
        };
        let pool = |any: bool| {
            let mut all = List::<u8, 64>::default();
            for (i, f) in self.lib.finds.iter().enumerate() {
                let i = i as u8;
                let known = self.finds.contains(&i) || not.contains(&i);
                if !known && f.grand == grand && (any || f.rarity == rarity) {
                    all.push(i);
                }
            }
            all
        };
        let mut all = pool(grand);
        if all.is_empty() {
            all = pool(true);
        }
        (!all.is_empty()).then(|| all[dice.random_range(0..all.len())])
    }
    fn stumble(&mut self, log: &mut impl Log) {
        let mut dice = self.luck(purpose::FIND);
        match self.dig(false, &mut dice, &[]) {
            Some(find) => self.own(find, log),
            None => self.pay(60, log),
        }
    }
    /// A card to offer. Sharp ones turn up more often further down.
    fn draft(&self, dice: &mut Dice, rare: i16, not: &[Item]) -> Item {
        let roll = dice.random_range(0..100);
        let rarity = match roll {
            r if r < rare => Rarity::Rare,
            r if r < rare + 35 => Rarity::Uncommon,
            _ => Rarity::Common,
        };
        let item = self.of(rarity, dice, not);
        let sharp = item.sharp || dice.random_range(0..100) < 12 * i16::from(self.depth);
        Item { sharp, ..item }
    }
    fn of(&self, rarity: Rarity, dice: &mut Dice, not: &[Item]) -> Item {
        let mut all = List::<u8, 64>::default();
        for (i, c) in self.lib.cards.iter().enumerate() {
            let known = not.iter().any(|n| usize::from(n.def) == i);
            if c.rarity == rarity && !known {
                all.push(i as u8);
            }
        }
        Item {
            def: all[dice.random_range(0..all.len())],
            sharp: false,
        }
    }

    // ── After a fight ───────────────────────────────────────────
    fn victory(&mut self, log: &mut impl Log) {
        let rank = self.fight.rank;
        self.trigger(When::Won, log);
        let mend = self.perk(|p| p.mend);
        self.you.status = [0; STATUSES];
        self.you.guard = 0;
        log.note(|| Event::Won { rank });
        self.heal(mend, log);
        if rank == Rank::Guardian && self.depth + 1 == DEPTHS {
            self.phase = Phase::Won;
            return;
        }
        let mut dice = self.luck(purpose::LOOT);
        let pay = match rank {
            Rank::Easy | Rank::Fight => dice.random_range(12..=20),
            Rank::Brute => dice.random_range(28..=38),
            Rank::Guardian => dice.random_range(80..=100),
        };
        self.pay(pay * (100 + self.perk(|p| p.pearls)) / 100, log);
        if rank == Rank::Brute {
            self.stumble(log);
        }
        let rare = match rank {
            Rank::Easy | Rank::Fight => 4,
            Rank::Brute => 14,
            Rank::Guardian => 100,
        };
        self.loot.clear();
        let extra: usize = (self.finds.iter())
            .map(|&f| usize::from(self.lib.find(f).perks.choice))
            .sum();
        for _ in 0..(3 + extra).min(5) {
            let item = self.draft(&mut dice, rare, &self.loot);
            self.loot.push(item);
        }
        self.phase = Phase::Loot;
    }
    /// The card is picked, what now?
    fn ascend(&mut self, log: &mut impl Log) {
        self.loot.clear();
        if self.fight.rank != Rank::Guardian {
            self.phase = Phase::Map;
            return;
        }
        let mut dice = self.luck(purpose::GRAND);
        self.grand.clear();
        for _ in 0..3 {
            if let Some(find) = self.dig(true, &mut dice, &self.grand.clone()) {
                self.grand.push(find);
            }
        }
        self.phase = Phase::Grand;
        if self.grand.is_empty() {
            self.descend(log);
        }
    }
    fn descend(&mut self, log: &mut impl Log) {
        self.depth += 1;
        self.row = 0;
        self.fight.rank = Rank::Easy;
        let depth = self.depth;
        log.note(|| Event::Down { depth });
        // The way down is quiet, and there is time to catch your breath.
        let n = (self.you.limit - self.you.health) * 3 / 4;
        self.heal(n, log);
        self.chart();
        self.phase = Phase::Map;
    }

    // ── The trader and the crab ─────────────────────────────────
    fn trade(&mut self) {
        let mut dice = self.luck(purpose::STALL);
        let off = 100 - self.perk(|p| p.discount).min(80);
        self.stock.clear();
        self.fee = FEE * off / 100;
        let mut cards = List::<Item, 5>::default();
        for i in 0..5 {
            let item = self.draft(&mut dice, if i == 4 { 45 } else { 8 }, &cards);
            cards.push(item);
            let base = match self.lib.card(item.def).rarity {
                Rarity::Rare => 130,
                Rarity::Uncommon => 70,
                _ => 45,
            };
            let price = base * dice.random_range(90..=110) / 100 * off / 100;
            self.stock.push(Stock {
                ware: Ware::Card(item),
                price,
                sold: false,
            });
        }
        let mut finds = List::<u8, 3>::default();
        for _ in 0..3 {
            let Some(find) = self.dig(false, &mut dice, &finds) else {
                break;
            };
            finds.push(find);
            let base = match self.lib.find(find).rarity {
                Rarity::Rare => 210,
                Rarity::Uncommon => 170,
                _ => 130,
            };
            let price = base * dice.random_range(90..=110) / 100 * off / 100;
            self.stock.push(Stock {
                ware: Ware::Find(find),
                price,
                sold: false,
            });
        }
        self.phase = Phase::Trader;
    }
    fn haggle(&mut self) {
        let mut dice = self.luck(purpose::DEAL);
        let mut fresh = List::<u8, 32>::default();
        for i in 0..self.lib.deals.len() as u8 {
            if self.seen & 1 << i == 0 {
                fresh.push(i);
            }
        }
        if fresh.is_empty() {
            self.seen = 0;
            return self.haggle();
        }
        let deal = fresh[dice.random_range(0..fresh.len())];
        self.seen |= 1 << deal;
        self.phase = Phase::Deal(deal);
    }
    fn settle(&mut self, log: &mut impl Log) {
        while !self.owed.is_empty() {
            let Owed(term) = self.owed.remove(0);
            match term {
                Term::Health(n) if n > 0 => self.heal(n, log),
                Term::Health(n) => {
                    self.you.health = (self.you.health + n).max(1);
                    log.note(|| Event::Ache {
                        on: 0,
                        lost: -n,
                        status: None,
                    });
                }
                Term::Limit(n) => self.grow(n, log),
                Term::Pearls(n) => self.pay(n, log),
                Term::Find => self.stumble(log),
                Term::Card(rarity) => {
                    let mut dice = self.luck(purpose::DEAL);
                    let item = self.of(rarity, &mut dice, &[]);
                    self.gain(item, log);
                }
                Term::Lucky(n) => {
                    let mut dice = self.luck(purpose::DEAL);
                    for _ in 0..n {
                        let mut dull = List::<u8, DECK>::default();
                        for i in 0..self.deck.len() {
                            if self.sharpens(i) {
                                dull.push(i as u8);
                            }
                        }
                        if !dull.is_empty() {
                            self.better(dull[dice.random_range(0..dull.len())], log);
                        }
                    }
                }
                Term::Ballast(n) => {
                    for _ in 0..n {
                        let def = self.lib.ballast;
                        self.gain(Item { def, sharp: false }, log);
                    }
                }
                Term::Drop | Term::Sharpen | Term::Twin => {
                    self.phase = Phase::Deck(term);
                    if self.affords(term) {
                        return;
                    }
                }
            }
        }
        self.phase = Phase::Map;
    }
}
