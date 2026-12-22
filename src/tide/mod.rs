//! High Tide, a solo game of poker hands. The sea comes in 18 times, a little
//! higher each time, and each hand you play piles up points against it. Between
//! the tides you buy shells, which change what hands are worth and each other.
//!
//! A run is one flat value, like a duel. All luck follows from the seed and the
//! place in the run, so two players with one seed meet the same cards, stalls
//! and guests, however differently they play.
pub mod brain;
pub mod cards;
#[cfg(not(target_arch = "wasm32"))]
pub mod lab;
mod score;
pub mod table;
#[cfg(test)]
mod tests;
pub mod text;
#[cfg(target_arch = "wasm32")]
mod web;
pub mod weigh;

use crate::list::List;
use cards::*;
pub use score::{Scene, Tally};
use serde::{Deserialize, Serialize};

pub const SHELF: usize = 5;
pub const KIT: usize = 2;
pub const HAND: usize = 14;
pub const DECK: usize = 80;
/// The most cards in one hand or discard.
pub const PLAY: u32 = 5;
const STAR: i16 = 3;
const BOTTLE: i16 = 3;
const REROLL: i16 = 4;
/// One pearl of interest for every five, up to this many.
const INTEREST: i16 = 5;

/// `id` tells copies apart and stays with a card whatever happens to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Card {
    pub id: u8,
    pub rank: u8,
    pub suit: Suit,
    pub coat: Coat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mine {
    pub shell: u8,
    pub grown: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ware {
    Shell(u8),
    Star(Kind),
    Bottle(u8),
}
impl Default for Ware {
    fn default() -> Self {
        Self::Shell(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Tide,
    Stall,
    Won,
    Lost,
}

/// Bits of a mask are places in the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Play(u16),
    Discard(u16),
    Pour {
        bottle: u8,
        cards: u16,
    },
    Buy(u8),
    Sell(u8),
    /// Move a shell to another place on the shelf.
    Shift {
        from: u8,
        to: u8,
    },
    Reroll,
    Leave,
}

/// Something the page can show. Numbers after `points` and `mult` are running
/// totals.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum Event {
    Hand {
        kind: Kind,
        cards: Vec<u8>,
        scoring: Vec<u8>,
        points: f64,
        mult: f64,
    },
    /// A card or a shell changed the score. `on` is the card it is about.
    Gain {
        shell: Option<u8>,
        on: Option<u8>,
        act: Gain,
        n: f64,
        points: f64,
        mult: f64,
    },
    Score {
        total: f64,
        score: f64,
    },
    /// The hand counts for nothing, because the guest has seen it before.
    Stale,
    Shatter {
        card: u8,
    },
    Toll {
        pearls: i16,
    },
    Stolen {
        cards: Vec<u8>,
    },
    Discard {
        cards: Vec<u8>,
    },
    Drawn {
        cards: Vec<u8>,
    },
    Broke {
        shell: u8,
    },
    Ate {
        shell: u8,
        meal: u8,
    },
    Pay {
        reward: i16,
        hands: i16,
        interest: i16,
        gilded: i16,
    },
    Beaten,
    Won,
    Lost,
    Bought {
        offer: u8,
    },
    Sold {
        shell: u8,
        pearls: i16,
    },
    Poured {
        bottle: u8,
        cards: Vec<u8>,
    },
    Star {
        kind: Kind,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Gain {
    Points,
    Mult,
    Times,
    Pearls,
    Again,
    Grow,
}

/// Search ignores events, so they are only built for someone who listens.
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

/// A short, fast stream of numbers from a seed and a place in the run.
struct Dice(u64);
impl Dice {
    fn new(seed: u64, purpose: u64, at: u64) -> Self {
        Self(mix(seed ^ mix(purpose << 32 ^ at)))
    }
    fn below(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        (((mix(self.0) >> 32) * u64::from(n)) >> 32) as u32
    }
}
fn mix(mut x: u64) -> u64 {
    x = (x ^ x >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ x >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ x >> 31
}
mod purpose {
    pub const DECK: u64 = 1;
    pub const STALL: u64 = 2;
    pub const GUEST: u64 = 3;
    pub const LUCK: u64 = 4;
}

#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub lib: &'static Library,
    pub seed: u64,
    pub phase: Phase,
    /// Tides beaten so far, which is also the number of the one coming in.
    pub tide: u8,
    pub score: f64,
    pub hands: u8,
    pub discards: u8,
    pub pearls: i16,
    pub shelf: List<Mine, SHELF>,
    pub kit: List<u8, KIT>,
    pub offers: List<(Ware, i16), 5>,
    pub rerolls: u8,
    /// Stars for each kind of hand. Everyone starts with one.
    pub levels: [u8; KINDS],
    pub played: [u8; KINDS],
    /// Kinds played during this tide, one bit each.
    pub used: u16,
    /// The guest of this night, the suit it inks and who came before.
    pub guest: u8,
    pub ink: Suit,
    pub seen: u32,
    /// The shell a guest holds shut during the next hand.
    pub pinched: Option<u8>,
    /// Sorted from high to low, which is also how cards score.
    pub hand: List<Card, HAND>,
    /// The next card is the last one. The order is hidden from the player.
    pub deck: List<Card, DECK>,
    pub spent: List<Card, DECK>,
    next_id: u8,
    /// Counts lucky moments, so that each gets a roll of its own.
    rolls: u16,
}

fn sorted(hand: &mut [Card]) {
    // A coat that multiplies does best after its equals have added.
    hand.sort_unstable_by_key(|c| {
        (
            std::cmp::Reverse(c.rank),
            c.coat == Coat::Glass,
            std::cmp::Reverse(c.suit as u8),
            c.id,
        )
    });
}

pub fn places(mask: u16) -> impl DoubleEndedIterator<Item = usize> {
    (0..16).filter(move |i| mask & 1 << i != 0)
}
/// From the last place to the first, so that removing cards moves none of the
/// places still to come.
fn falling(mask: u16) -> impl Iterator<Item = usize> {
    places(mask).rev()
}

impl Run {
    pub fn new(lib: &'static Library, seed: u64) -> Self {
        let mut run = Self {
            lib,
            seed,
            phase: Phase::Tide,
            tide: 0,
            score: 0.,
            hands: 0,
            discards: 0,
            pearls: lib.pearls,
            shelf: List::default(),
            kit: List::default(),
            offers: List::default(),
            rerolls: 0,
            levels: [1; KINDS],
            played: [0; KINDS],
            used: 0,
            guest: 0,
            ink: Suit::Clubs,
            seen: 0,
            pinched: None,
            hand: List::default(),
            deck: List::default(),
            spent: List::default(),
            next_id: 0,
            rolls: 0,
        };
        for suit in SUITS {
            for rank in 2..=14 {
                let id = run.fresh_id();
                let coat = Coat::None;
                run.deck.push(Card {
                    id,
                    rank,
                    suit,
                    coat,
                });
            }
        }
        run.begin(&mut ());
        run
    }

    fn fresh_id(&mut self) -> u8 {
        self.next_id += 1;
        self.next_id
    }
    fn dice(&self, purpose: u64, at: u64) -> Dice {
        Dice::new(self.seed, purpose, at)
    }
    fn luck(&mut self) -> Dice {
        self.rolls += 1;
        self.dice(purpose::LUCK, self.rolls.into())
    }

    /// The last night stays after its last tide is beaten.
    pub fn night(&self) -> u8 {
        self.tide.min(self.lib.tides() - 1) / 3
    }
    /// The guest while it is at the table, which is every third tide.
    pub fn visitor(&self) -> Option<&'static Guest> {
        (self.phase == Phase::Tide && self.tide % 3 == 2)
            .then(|| &self.lib.guests[usize::from(self.guest)])
    }
    pub fn height(&self, tide: u8) -> f64 {
        let night = usize::from(tide / 3);
        let base = self.lib.nights[night.min(self.lib.nights.len() - 1)];
        let mut height = base * self.lib.rise[usize::from(tide % 3)];
        // Only tonight's guest has been announced. A new night starts after the stall.
        let new = self.phase == Phase::Stall && self.tide.is_multiple_of(3);
        if tide % 3 == 2 && tide / 3 == self.night() && !new {
            height *= self.lib.guests[usize::from(self.guest)]
                .height
                .unwrap_or(1.);
        }
        height
    }
    pub fn target(&self) -> f64 {
        self.height(self.tide.min(self.lib.tides() - 1))
    }
    pub fn shell(&self, at: usize) -> &'static Shell {
        &self.lib.shells[usize::from(self.shelf[at].shell)]
    }
    pub fn rules(&self) -> Rules {
        let mut all = Rules::default();
        for (i, mine) in self.shelf.iter().enumerate() {
            if self.pinched == Some(i as u8) {
                continue;
            }
            let r = self.lib.shells[usize::from(mine.shell)].rules;
            all.hand += r.hand;
            all.hands += r.hands;
            all.discards += r.discards;
            all.short |= r.short;
            all.skips |= r.skips;
            all.blend |= r.blend;
            all.every |= r.every;
        }
        all
    }
    pub fn hand_size(&self) -> usize {
        let guest = self.visitor().map_or(0, |g| g.hand);
        // A shell held shut for one hand does not take cards with it.
        let shells: i8 = (0..self.shelf.len())
            .map(|i| self.shell(i).rules.hand)
            .sum();
        (self.lib.hand as i8 + shells + guest).clamp(1, HAND as i8 - 2) as usize
    }
    pub fn price(&self, at: usize) -> i16 {
        (self.shell(at).cost / 2).max(1)
    }
    pub fn reroll_price(&self) -> i16 {
        REROLL + i16::from(self.rerolls)
    }
    /// Every card you own, wherever it is.
    pub fn owned(&self) -> impl Iterator<Item = &Card> {
        self.deck
            .iter()
            .chain(self.hand.iter())
            .chain(self.spent.iter())
    }

    fn begin(&mut self, log: &mut impl Log) {
        self.phase = Phase::Tide;
        self.offers.clear();
        self.score = 0.;
        self.used = 0;
        self.pinched = None;
        if self.tide.is_multiple_of(3) {
            self.announce();
        }
        for i in (0..self.shelf.len()).rev() {
            for e in &self.shell(i).effects {
                match e.act {
                    _ if e.when != When::Start => {}
                    Act::Eat(n) if i + 1 < self.shelf.len() => {
                        self.shelf.remove(i + 1);
                        self.shelf[i].grown += n as f32;
                        log.note(|| Event::Ate {
                            shell: i as u8,
                            meal: i as u8 + 1,
                        });
                    }
                    Act::Grow(n) => self.shelf[i].grown += n as f32,
                    Act::Pearls(n) => self.pearls += n,
                    _ => {}
                }
            }
        }
        (self.hands, self.discards) = self.allowance();
        while let Some(card) = self.hand.pop().or_else(|| self.spent.pop()) {
            self.deck.push(card);
        }
        self.shuffle();
        self.pinch();
        self.fill(log);
    }

    /// Each card gets its place from its own number, so a deck with a few
    /// changes still comes in much the same order.
    fn shuffle(&mut self) {
        let salt = mix(self.seed ^ mix(purpose::DECK << 32 ^ u64::from(self.tide)));
        self.deck
            .sort_unstable_by_key(|c| mix(salt ^ mix(u64::from(c.id))));
    }

    fn announce(&mut self) {
        let last = usize::from(self.night()) + 1 == self.lib.nights.len();
        let guests = self.lib.guests.iter().enumerate();
        let fits: List<u8, 32> = guests.fold(List::default(), |mut list, (i, g)| {
            if g.last == last && self.seen & 1 << i == 0 {
                list.push(i as u8);
            }
            list
        });
        let mut dice = self.dice(purpose::GUEST, self.tide.into());
        self.guest = fits[dice.below(fits.len() as u32) as usize];
        self.ink = SUITS[dice.below(4) as usize];
        self.seen |= 1 << self.guest;
    }

    fn pinch(&mut self) {
        self.pinched = None;
        let shells = self.shelf.len() as u32;
        if shells > 0 && self.visitor().is_some_and(|g| g.pinches) {
            self.pinched = Some(self.luck().below(shells) as u8);
        }
    }

    fn fill(&mut self, log: &mut impl Log) {
        let size = self.hand_size();
        let known = self.hand;
        while self.hand.len() < size
            && let Some(card) = self.deck.pop()
        {
            self.hand.push(card);
        }
        sorted(&mut self.hand);
        log.note(|| Event::Drawn {
            cards: (self.hand.iter())
                .filter(|c| !known.contains(c))
                .map(|c| c.id)
                .collect(),
        });
    }

    fn ids(&self, cards: u16) -> Vec<u8> {
        places(cards).map(|i| self.hand[i].id).collect()
    }
    /// Move cards from the hand to the spent ones, except those in `lost`, which
    /// are gone for good.
    fn take(&mut self, cards: u16, lost: u16) {
        for i in falling(cards) {
            let card = self.hand.remove(i);
            if lost & 1 << i == 0 {
                self.spent.push(card);
            }
        }
    }

    /// Whether an action makes sense now. `actions` lists the moves worth
    /// considering, but a player is free to do anything that passes here.
    /// The hands and discards this tide starts with, known before it comes in.
    pub fn allowance(&self) -> (u8, u8) {
        let rules = self.rules();
        let guest = (self.tide % 3 == 2).then(|| &self.lib.guests[usize::from(self.guest)]);
        let hands = self.lib.hands as i8 + rules.hands + guest.map_or(0, |g| g.hands);
        let discards = match guest {
            Some(g) if g.no_discards => 0,
            _ => (self.lib.discards as i8 + rules.discards).max(0),
        };
        (hands.max(1) as u8, discards as u8)
    }

    pub fn legal(&self, action: Action) -> bool {
        let fits = |cards: u16| cards >> self.hand.len() == 0;
        let picked = |cards: u16| fits(cards) && (1..=PLAY).contains(&cards.count_ones());
        let open = matches!(self.phase, Phase::Tide | Phase::Stall);
        match action {
            Action::Play(cards) => {
                let few = self.visitor().map_or(0, |g| g.min_cards.into());
                self.phase == Phase::Tide
                    && picked(cards)
                    && cards.count_ones() >= few.min(self.hand.len() as u32)
            }
            Action::Discard(cards) => {
                self.phase == Phase::Tide && picked(cards) && self.discards > 0
            }
            Action::Pour { bottle, cards } => {
                let Some(&b) = self.kit.get(usize::from(bottle)) else {
                    return false;
                };
                let b = &self.lib.bottles[usize::from(b)];
                let n = cards.count_ones();
                let ready = match b.pour {
                    Pour::Shell => !self.shelf.full(),
                    Pour::Copy => !self.hand.full() && self.room(),
                    _ => true,
                };
                open && ready
                    && if b.cards == 0 {
                        n == 0
                    } else {
                        self.phase == Phase::Tide
                            && fits(cards)
                            && (1..=b.cards.into()).contains(&n)
                    }
            }
            Action::Buy(at) => {
                let Some(&(ware, price)) = self.offers.get(usize::from(at)) else {
                    return false;
                };
                let room = match ware {
                    Ware::Shell(_) => !self.shelf.full(),
                    Ware::Bottle(_) => !self.kit.full(),
                    Ware::Star(_) => true,
                };
                self.phase == Phase::Stall && price <= self.pearls && room
            }
            Action::Sell(at) => open && usize::from(at) < self.shelf.len(),
            Action::Shift { from, to } => {
                let n = self.shelf.len();
                open && from != to && usize::from(from) < n && usize::from(to) < n
            }
            Action::Reroll => self.phase == Phase::Stall && self.reroll_price() <= self.pearls,
            Action::Leave => self.phase == Phase::Stall,
        }
    }
    /// Room for one more card in the piles.
    fn room(&self) -> bool {
        self.owned().count() < DECK
    }

    pub fn apply(&mut self, action: Action, log: &mut impl Log) {
        debug_assert!(self.legal(action), "{action:?}");
        match action {
            Action::Play(cards) => self.play(cards, log),
            Action::Discard(cards) => self.discard(cards, log),
            Action::Pour { bottle, cards } => self.pour(bottle, cards, log),
            Action::Buy(at) => self.buy(at, log),
            Action::Sell(at) => {
                let pearls = self.price(at.into());
                self.pearls += pearls;
                self.shelf.remove(at.into());
                // The guest lets go of a shell that is no longer there.
                self.pinched = match self.pinched {
                    Some(p) if p == at => None,
                    Some(p) if p > at => Some(p - 1),
                    p => p,
                };
                log.note(|| Event::Sold { shell: at, pearls });
            }
            Action::Shift { from, to } => {
                let mine = self.shelf.remove(from.into());
                self.shelf.insert(to.into(), mine);
                self.pinched = self.pinched.map(|p| match p {
                    p if p == from => to,
                    p if from < p && p <= to => p - 1,
                    p if to <= p && p < from => p + 1,
                    p => p,
                });
            }
            Action::Reroll => {
                self.pearls -= self.reroll_price();
                self.rerolls += 1;
                self.stock();
            }
            Action::Leave => self.begin(log),
        }
    }

    fn play(&mut self, cards: u16, log: &mut impl Log) {
        let guest = self.visitor();
        let tally = self.scene().tally(cards, log);
        let kind = 1 << tally.kind as u16;
        let stale = guest.is_some_and(|g| g.once) && self.used & kind != 0;
        let total = if stale { 0. } else { tally.total() };
        self.score += total;
        if stale {
            log.note(|| Event::Stale);
        }
        log.note(|| Event::Score {
            total,
            score: self.score,
        });
        self.pearls += tally.pearls;
        for (mine, grown) in self.shelf.iter_mut().zip(tally.grown) {
            mine.grown += grown;
        }
        if let Some(toll) = guest.map(|g| g.toll).filter(|&t| t > 0) {
            let toll = (toll * cards.count_ones() as i16).min(self.pearls.max(0));
            self.pearls -= toll;
            log.note(|| Event::Toll { pearls: toll });
        }
        self.used |= kind;
        self.played[tally.kind as usize] += 1;
        self.hands -= 1;
        let mut shattered = 0;
        for i in places(tally.scoring) {
            let card = self.hand[i];
            if card.coat == Coat::Glass && !self.blank(card) && self.luck().below(BRITTLE) == 0 {
                shattered |= 1 << i;
                log.note(|| Event::Shatter { card: card.id });
            }
        }
        self.take(cards, shattered);
        if self.score >= self.target() {
            return self.beat(log);
        }
        let steals = self.visitor().map_or(0, |g| g.steals);
        let mut stolen = vec![];
        for _ in 0..steals {
            if self.hand.is_empty() {
                break;
            }
            let at = self.luck().below(self.hand.len() as u32) as usize;
            let card = self.hand.remove(at);
            stolen.push(card.id);
            self.spent.push(card);
        }
        if !stolen.is_empty() {
            log.note(|| Event::Stolen { cards: stolen });
        }
        if self.hands == 0 || self.hand.is_empty() && self.deck.is_empty() {
            self.phase = Phase::Lost;
            log.note(|| Event::Lost);
            return;
        }
        self.pinch();
        self.fill(log);
    }

    fn beat(&mut self, log: &mut impl Log) {
        log.note(|| Event::Beaten);
        let coins = |c: &&Card| c.coat == Coat::Gilded && !self.blank(**c);
        let gilded = GILDED * self.hand.iter().filter(coins).count() as i16;
        let interest = (self.pearls / 5).clamp(0, INTEREST);
        let reward = self.lib.reward[usize::from(self.tide % 3)];
        let hands = self.hands.into();
        for i in (0..self.shelf.len()).rev() {
            for e in self.shell(i).effects.iter().filter(|e| e.when == When::End) {
                if e.odds.is_some_and(|n| self.luck().below(n) != 0) {
                    continue;
                }
                match e.act {
                    Act::Pearls(n) => {
                        let n = n * e.per.map_or(1., |per| self.scene().count(per, None)) as i16;
                        self.pearls += n;
                        log.note(|| Event::Gain {
                            shell: Some(i as u8),
                            on: None,
                            act: Gain::Pearls,
                            n: n.into(),
                            points: 0.,
                            mult: 0.,
                        });
                    }
                    Act::Grow(n) => self.shelf[i].grown += n as f32,
                    Act::Break => {
                        self.shelf.remove(i);
                        log.note(|| Event::Broke { shell: i as u8 });
                        break;
                    }
                    _ => {}
                }
            }
        }
        self.pearls += reward + hands + interest + gilded;
        log.note(|| Event::Pay {
            reward,
            hands,
            interest,
            gilded,
        });
        self.tide += 1;
        self.pinched = None;
        if self.tide == self.lib.tides() {
            self.phase = Phase::Won;
            log.note(|| Event::Won);
            return;
        }
        self.phase = Phase::Stall;
        self.rerolls = 0;
        self.stock();
    }

    fn discard(&mut self, cards: u16, log: &mut impl Log) {
        let scene = self.scene();
        let (mut pearls, mut grown) = (0, [0.; SHELF]);
        log.note(|| Event::Discard {
            cards: self.ids(cards),
        });
        for i in places(cards) {
            scene.discarded(self.hand[i], &mut pearls, &mut grown, log);
        }
        self.pearls += pearls;
        for (mine, grown) in self.shelf.iter_mut().zip(grown) {
            mine.grown += grown;
        }
        self.discards -= 1;
        self.take(cards, 0);
        self.fill(log);
    }

    fn pour(&mut self, at: u8, cards: u16, log: &mut impl Log) {
        let bottle = self.kit.remove(at.into());
        log.note(|| Event::Poured {
            bottle,
            cards: self.ids(cards),
        });
        let pour = self.lib.bottles[usize::from(bottle)].pour;
        for i in falling(cards) {
            let card = &mut self.hand[i];
            match pour {
                Pour::Coat(coat) => card.coat = coat,
                Pour::Dye(suit) => card.suit = suit,
                Pour::Raise => card.rank = (card.rank + 1).min(14),
                Pour::Destroy => {
                    self.hand.remove(i);
                }
                Pour::Copy => {
                    let card = Card {
                        id: self.fresh_id(),
                        ..self.hand[i]
                    };
                    self.hand.push(card);
                }
                _ => {}
            }
        }
        match pour {
            Pour::Riches(most) => self.pearls += self.pearls.clamp(0, most),
            Pour::Shell => {
                let mut dice = self.luck();
                if let Some(shell) = self.find(&mut dice, &[]) {
                    self.shelve(shell);
                }
            }
            Pour::Star => {
                let kind = self.favorite();
                self.star(kind, log);
            }
            _ => {}
        }
        sorted(&mut self.hand);
    }

    /// The kind of hand played most, the stronger one if several are level.
    pub fn favorite(&self) -> Kind {
        *(ALL.iter().max_by_key(|&&k| self.played[k as usize])).unwrap_or(&Kind::Pair)
    }

    fn star(&mut self, kind: Kind, log: &mut impl Log) {
        self.levels[kind as usize] += 1;
        log.note(|| Event::Star { kind });
        for i in 0..self.shelf.len() {
            for e in self
                .shell(i)
                .effects
                .iter()
                .filter(|e| e.when == When::Star)
            {
                if let Act::Grow(n) = e.act {
                    self.shelf[i].grown += n as f32;
                }
            }
        }
    }

    /// Shells that multiply go to the right end, the others before them.
    fn shelve(&mut self, shell: u8) {
        let new = &self.lib.shells[usize::from(shell)];
        let grown = new.grown as f32;
        let n = self.shelf.len();
        let at = if new.multiplies() {
            n
        } else {
            (0..n).find(|&i| self.shell(i).multiplies()).unwrap_or(n)
        };
        self.shelf.insert(at, Mine { shell, grown });
    }

    fn buy(&mut self, at: u8, log: &mut impl Log) {
        let (ware, price) = self.offers.remove(at.into());
        self.pearls -= price;
        log.note(|| Event::Bought { offer: at });
        match ware {
            Ware::Shell(shell) => self.shelve(shell),
            Ware::Bottle(bottle) => {
                self.kit.push(bottle);
            }
            Ware::Star(kind) => self.star(kind, log),
        }
    }

    /// A random shell you do not own, and none of `others`.
    fn find(&self, dice: &mut Dice, others: &[(Ware, i16)]) -> Option<u8> {
        let rarity = match dice.below(100) {
            0..62 => Rarity::Common,
            62..92 => Rarity::Uncommon,
            _ => Rarity::Rare,
        };
        for _ in 0..200 {
            let i = dice.below(self.lib.shells.len() as u32) as u8;
            let taken = self.shelf.iter().any(|m| m.shell == i)
                || others.iter().any(|o| o.0 == Ware::Shell(i));
            if !taken && self.lib.shells[usize::from(i)].rarity == rarity {
                return Some(i);
            }
        }
        None
    }

    /// Three shells, a star and a bottle.
    fn stock(&mut self) {
        self.offers.clear();
        let at = u64::from(self.tide) << 8 | u64::from(self.rerolls);
        let mut dice = self.dice(purpose::STALL, at);
        for _ in 0..3 {
            if let Some(i) = self.find(&mut dice, &self.offers) {
                let cost = self.lib.shells[usize::from(i)].cost;
                self.offers.push((Ware::Shell(i), cost));
            }
        }
        // The two rarest hands only once you have shown one.
        let kinds = loop {
            let kind = ALL[dice.below(KINDS as u32) as usize];
            if kind < Kind::StraightFlush || self.played[kind as usize] > 0 {
                break kind;
            }
        };
        self.offers.push((Ware::Star(kinds), STAR));
        let bottle = dice.below(self.lib.bottles.len() as u32) as u8;
        self.offers.push((Ware::Bottle(bottle), BOTTLE));
    }

    /// Replace everything the player cannot know: the order of the deck and all
    /// luck to come.
    pub fn reseed(&mut self, seed: u64) {
        self.seed = seed;
        self.shuffle();
    }
}
