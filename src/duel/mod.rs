//! A two-player card battler. Position, rules and card data are separate:
//! `cards` defines what a card says, `rules` resolves it, `brain` plays it and
//! `table` runs a match between a person and the computer.
#[cfg(not(target_arch = "wasm32"))]
mod arena;
mod brain;
mod cards;
pub mod import;
#[cfg(not(target_arch = "wasm32"))]
pub mod lab;
#[cfg(not(target_arch = "wasm32"))]
mod learn;
mod list;
mod moments;
mod reader;
mod rules;
mod style;
pub mod table;
#[cfg(test)]
mod tests;
mod text;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use learn::batch;

use cards::{
    Amount, Aura, CardId, Deck, Def, Effect, Filter, Group, Keys, Kind, Library, Measure, Mode,
    Target,
};
use list::List;
use rand::{
    Rng, RngCore,
    seq::{IndexedRandom, SliceRandom},
};
use serde::{Serialize, Serializer};
use style::Taste;

pub const BOARD: usize = 7;
pub const HAND: usize = 10;
pub const HEALTH: i16 = 30;
pub const CRYSTALS: u8 = 10;
pub const SECRETS: usize = 5;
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
    /// Hand position, target, and where a unit joins the line.
    Play(u8, Option<Who>, u8),
    Attack(Who, Who),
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
    Found(u16),
    /// A copy of something the other player holds or has yet to draw.
    Copied,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub def: CardId,
    pub origin: Origin,
    /// Costs this much less than printed.
    pub less: i8,
}
impl Card {
    pub fn new(def: CardId, origin: Origin) -> Self {
        Self {
            def,
            origin,
            less: 0,
        }
    }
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
    /// Keywords until the end of the turn.
    brief: Keys,
    /// What auras add. `Duel::refresh` keeps these current.
    lent: Lent,
    pub swings: u8,
    pub fresh: bool,
    pub frozen: bool,
    pub silent: bool,
    doomed: bool,
    /// Goes back to the other side at the end of the turn.
    loan: bool,
    /// Extra text given to this unit.
    pub charms: List<CardId, 2>,
}
impl Unit {
    fn new(uid: u16, card: &Def, def: CardId) -> Self {
        Self {
            uid,
            def,
            attack: card.attack,
            health: card.health,
            max: card.health,
            keys: card.keys,
            ..Self::default()
        }
    }
    fn alive(&self) -> bool {
        self.health > 0 && !self.doomed
    }
    /// Every keyword it has right now, from whatever source.
    pub fn abilities(&self) -> Keys {
        self.keys | self.brief | self.lent.keys
    }
    /// At least one of these.
    pub fn has(&self, keys: Keys) -> bool {
        self.abilities().intersects(keys)
    }
    /// The cards whose text applies to it.
    fn texts(&self) -> impl Iterator<Item = CardId> + use<> {
        let charm = |i| self.charms.get(i).copied().unwrap_or_default();
        [self.def, charm(0), charm(1)]
            .into_iter()
            .take(1 + self.charms.len())
            .skip(usize::from(self.silent))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Lent {
    attack: i16,
    health: i16,
    keys: Keys,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weapon {
    pub def: CardId,
    pub attack: i16,
    /// Zero means no weapon.
    pub durability: i16,
}

/// The next card of this sort costs less this turn.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Promise {
    kind: Kind,
    trap: bool,
    less: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub power: CardId,
    pub health: i16,
    pub armor: i16,
    pub mana: u8,
    pub crystals: u8,
    pub fatigue: i16,
    pub spells: u8,
    /// Cards played this turn.
    pub played: u8,
    pub powered: bool,
    /// Mana locked now, and mana that will be locked next turn.
    pub locked: u8,
    pub owed: u8,
    pub weapon: Weapon,
    /// Attack until the end of the turn, on top of the weapon.
    pub fleeting: i16,
    pub swings: u8,
    pub frozen: bool,
    pub immune: bool,
    /// Extra damage of your spells and extra attack of your weapon.
    pub focus: i16,
    pub edge: i16,
    promise: Option<Promise>,
    /// Which class cards random effects may find.
    pub class: u16,
    pub secrets: List<Card, SECRETS>,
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
            .any(|u| u.has(Keys::GUARD) && !u.has(Keys::STEALTH | Keys::IMMUNE))
    }
    pub fn armed(&self) -> bool {
        self.weapon.durability > 0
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
    /// The card a trigger is about, for units that have already left.
    card: CardId,
    /// Spells deal extra damage and have none of a unit's keywords.
    spell: bool,
}
impl Task {
    fn view(&self) -> Ctx {
        Ctx {
            seat: self.seat,
            this: self.this,
            picked: self.picked,
        }
    }
}

/// From where an effect or filter looks at the table.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ctx {
    pub seat: u8,
    pub this: u16,
    pub picked: Option<Who>,
}

#[derive(Clone, Copy, Debug, Default)]
enum Offer {
    #[default]
    None,
    Cards(List<CardId, 3>, u16),
    /// The same, but these come from the deck.
    Deck(List<CardId, 3>),
    Modes(&'static [Mode], Task),
    /// A target for the mode just chosen.
    Aims(List<Who, 16>, &'static [Effect], Task),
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
    tasks: List<Task, 24>,
    dice: Dice,
    next: u16,
    /// The unit that entered play last, or zero if there was no room.
    newest: u16,
    /// The card sets that random effects draw from.
    era: u64,
    /// Whether anything in play has an aura. Most tables have none.
    lit: bool,
    /// What each side wants besides winning, while the computer searches.
    tastes: [Taste; 2],
}

impl Duel {
    /// A match between two of the library's own decks.
    pub fn new(lib: &'static Library, decks: [usize; 2], first: u8, seed: u64) -> Self {
        Self::with(lib, decks.map(|i| &lib.decks[i]), first, seed)
    }

    pub fn with(lib: &'static Library, decks: [&Deck; 2], first: u8, seed: u64) -> Self {
        let mut dice = Dice(seed);
        let players = [0, 1].map(|seat: u8| {
            let list = decks[usize::from(seat)];
            let mut cards = list.cards.clone();
            cards.shuffle(&mut dice);
            let mut deck = List::default();
            for card in cards {
                deck.push(card);
            }
            let mut hand = List::default();
            for _ in 0..if seat == first { 3 } else { 4 } {
                hand.push(Card::new(deck.pop().unwrap(), Origin::Deck));
            }
            Player {
                power: list.power,
                health: HEALTH,
                armor: if seat == first { 0 } else { lib.head_start },
                mana: 0,
                crystals: 0,
                fatigue: 0,
                spells: 0,
                played: 0,
                powered: false,
                locked: 0,
                owed: 0,
                weapon: Weapon::default(),
                fleeting: 0,
                swings: 0,
                frozen: false,
                immune: false,
                focus: 0,
                edge: 0,
                promise: None,
                class: list.class,
                secrets: List::default(),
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
            newest: 0,
            lit: false,
            tastes: Default::default(),
            era: decks[0].era | decks[1].era,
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

    /// Move the next card of the deck to the hand, outside of any rule. False if
    /// there is no card or no room.
    fn slip(&mut self, seat: u8) -> bool {
        let p = self.player_mut(seat);
        if p.hand.full() {
            return false;
        }
        let card = p.deck.pop();
        card.is_some_and(|id| p.hand.push(Card::new(id, Origin::Deck)))
    }

    /// Attack including temporary bonuses and other units' auras.
    pub fn power(&self, seat: u8, slot: usize) -> i16 {
        let u = &self.player(seat).board[slot];
        (u.attack + u.fleeting + u.lent.attack).max(0)
    }

    /// A hero swings a weapon only on their own turn.
    pub fn swing(&self, seat: u8) -> i16 {
        let p = self.player(seat);
        let weapon = if p.armed() && self.side == seat {
            p.weapon.attack + p.edge
        } else {
            0
        };
        (p.fleeting + weapon).max(0)
    }

    fn might(&self, who: Who) -> i16 {
        match who {
            Who::Hero(seat) => self.swing(seat),
            Who::Unit(uid) => self.find(uid).map_or(0, |(s, i)| self.power(s, i)),
        }
    }

    /// Work out again what every aura gives. Cheap when nothing has one.
    fn refresh(&mut self) {
        let lib = self.lib;
        let shines = |u: &Unit| !u.charms.is_empty() || (!u.silent && !lib[u.def].aura.is_empty());
        let lit = self.players.iter().any(|p| p.board.iter().any(shines));
        if !lit && !std::mem::replace(&mut self.lit, lit) {
            return;
        }
        self.lit = lit;
        let mut lent = [[Lent::default(); BOARD]; 2];
        let (mut focus, mut edge) = ([0; 2], [0; 2]);
        let holds = |g: &Self, have: Option<Amount>, ctx| have.is_none_or(|n| g.amount(n, ctx) > 0);
        for seat in [0, 1] {
            for (slot, unit) in self.player(seat).board.iter().enumerate() {
                for aura in unit.texts().flat_map(|id| &lib[id].aura) {
                    let ctx = Ctx {
                        seat,
                        this: unit.uid,
                        picked: None,
                    };
                    match *aura {
                        Aura::Bonus {
                            attack,
                            health,
                            keys,
                            to,
                            have,
                        } if holds(self, have, ctx) => {
                            let (attack, health) =
                                (self.amount(attack, ctx), self.amount(health, ctx));
                            let mut give = |s: u8, i: usize| {
                                let l = &mut lent[usize::from(s)][i];
                                l.attack += attack;
                                l.health += health;
                                l.keys |= keys;
                            };
                            match to {
                                Target::This => give(seat, slot),
                                Target::Neighbors => {
                                    for i in [slot.wrapping_sub(1), slot + 1] {
                                        if i < self.player(seat).board.len() {
                                            give(seat, i);
                                        }
                                    }
                                }
                                Target::All(f) => {
                                    for s in [0, 1] {
                                        for (i, u) in self.player(s).board.iter().enumerate() {
                                            if self.fits(f, ctx, Who::Unit(u.uid)) {
                                                give(s, i);
                                            }
                                        }
                                    }
                                }
                                _ => (),
                            }
                        }
                        Aura::Spells(n) => focus[usize::from(seat)] += n,
                        Aura::Weapon { n, have } if holds(self, have, ctx) => {
                            edge[usize::from(seat)] += n;
                        }
                        _ => (),
                    }
                }
            }
        }
        for (seat, p) in self.players.iter_mut().enumerate() {
            (p.focus, p.edge) = (focus[seat], edge[seat]);
            for (u, new) in p.board.iter_mut().zip(lent[seat]) {
                // Gaining health heals by as much. Losing it only lowers the cap.
                let gain = new.health - u.lent.health;
                u.max += gain;
                u.health = (u.health + gain.max(0)).min(u.max);
                u.lent = new;
            }
        }
    }

    /// What a card in hand costs its owner right now.
    pub fn price(&self, seat: u8, card: &Card) -> u8 {
        let def = &self.lib[card.def];
        let ctx = Ctx {
            seat,
            ..Ctx::default()
        };
        let mut cost = i16::from(def.cost) - self.amount(def.cheaper, ctx) - i16::from(card.less);
        for owner in [0, 1] {
            let board = &self.player(owner).board;
            for unit in board.iter().filter(|_| self.lit) {
                for aura in unit.texts().flat_map(|id| &self.lib[id].aura) {
                    if let Aura::Cheaper {
                        n,
                        kind,
                        side,
                        floor,
                    } = *aura
                        && side.covers(owner == seat)
                        && kind.is_none_or(|k| k == def.kind)
                    {
                        let floor = i16::from(floor).min(cost);
                        cost = (cost - i16::from(n)).max(floor);
                    }
                }
            }
        }
        if let Some(p) = self.player(seat).promise
            && p.kind == def.kind
            && (!p.trap || def.trap.is_some())
        {
            cost -= i16::from(p.less);
        }
        cost.clamp(0, 99) as u8
    }

    /// Every hero and living unit, starting with the given side.
    fn everyone(&self, seat: u8) -> impl Iterator<Item = Who> + '_ {
        [seat, 1 - seat].into_iter().flat_map(|s| {
            let board = self.player(s).board.iter().filter(|u| u.alive());
            std::iter::once(Who::Hero(s)).chain(board.map(|u| Who::Unit(u.uid)))
        })
    }

    fn fits(&self, f: Filter, ctx: Ctx, who: Who) -> bool {
        if f.rest && ctx.picked == Some(who) {
            return false;
        }
        let (owner, slot) = match who {
            Who::Hero(s) => (s, None),
            Who::Unit(uid) => match self.find(uid) {
                Some((s, slot)) => (s, Some(slot)),
                None => return false,
            },
        };
        let ours = owner == ctx.seat;
        let other = who != Who::Unit(ctx.this);
        let Some(slot) = slot else {
            let p = self.player(owner);
            let plain = f.tribe.is_empty()
                && f.keys.is_empty()
                && f.min_attack.is_none()
                && f.max_attack.is_none();
            return plain
                && (!f.damaged || p.health < HEALTH)
                && (!f.undamaged || p.health >= HEALTH)
                && (!f.frozen || p.frozen)
                && match f.group {
                    Group::Characters | Group::Others | Group::Heroes => true,
                    Group::Enemies => !ours,
                    Group::Allies => ours,
                    _ => false,
                };
        };
        let unit = &self.player(owner).board[slot];
        (match f.group {
            Group::Characters | Group::Units => true,
            Group::Others | Group::OtherUnits => other,
            Group::Enemies | Group::EnemyUnits => !ours,
            Group::Allies | Group::AllyUnits => ours,
            Group::OtherAllyUnits => ours && other,
            Group::This => !other,
            Group::Heroes => false,
        }) && (f.tribe.is_empty() || self.lib[unit.def].tribe.intersects(f.tribe))
            && unit.abilities().contains(f.keys)
            && (!f.damaged || unit.health < unit.max)
            && (!f.undamaged || unit.health >= unit.max)
            && (!f.frozen || unit.frozen)
            && f.min_attack.is_none_or(|n| self.power(owner, slot) >= n)
            && f.max_attack.is_none_or(|n| self.power(owner, slot) <= n)
    }

    /// Legal picks for a card or power. Hidden enemies cannot be aimed at, and
    /// some units are out of reach for spells.
    fn aims(&self, seat: u8, f: Filter, spell: bool) -> impl Iterator<Item = Who> + '_ {
        let ctx = Ctx {
            seat,
            ..Ctx::default()
        };
        self.everyone(seat).filter(move |&who| {
            self.fits(f, ctx, who)
                && match who {
                    Who::Hero(s) => s == seat || !self.player(s).immune,
                    Who::Unit(uid) => self.find(uid).is_some_and(|(s, i)| {
                        let u = &self.player(s).board[i];
                        !(spell && u.has(Keys::ELUSIVE))
                            && (s == seat || !u.has(Keys::STEALTH | Keys::IMMUNE))
                    }),
                }
        })
    }

    /// A random card this player may find, other than those already on offer.
    fn candidate(
        &self,
        pool: u16,
        seat: u8,
        taken: &[CardId],
        rng: &mut impl Rng,
    ) -> Option<CardId> {
        let (pool, list) = &self.lib.pools[usize::from(pool)];
        let (ours, theirs) = (self.player(seat).class, self.player(1 - seat).class);
        // Most cards qualify, so guessing beats building a list every time.
        for _ in 0..400 {
            let id = *list.choose(rng)?;
            let card = &self.lib[id];
            let open = match pool.from {
                cards::From::Ours => card.class == 0 || card.class & ours != 0,
                cards::From::Class => card.class & ours != 0,
                cards::From::Foe => card.class & theirs != 0,
                cards::From::Any => true,
            };
            if open && card.era & self.era != 0 && !taken.contains(&id) {
                return Some(id);
            }
        }
        None
    }

    #[inline]
    fn amount(&self, n: Amount, ctx: Ctx) -> i16 {
        match n {
            Amount::Fixed(n) => n,
            Amount::Each { each, n } => {
                let all = self.everyone(ctx.seat);
                n * all.filter(|&who| self.fits(each, ctx, who)).count() as i16
            }
            Amount::Of(m) => self.measure(m, ctx),
            Amount::Per { per, n } => n * self.measure(per, ctx),
            Amount::Picked { picked } => {
                i16::from(ctx.picked.is_some_and(|who| self.fits(picked, ctx, who)))
            }
            Amount::Held { held } => {
                let hand = self.player(ctx.seat).hand.iter();
                hand.filter(|c| self.lib[c.def].tribe.intersects(held))
                    .count() as i16
            }
            // Effects roll this for themselves. Everyone else wants an average.
            Amount::Between { low, high } => (low + high) / 2,
        }
    }

    fn measure(&self, m: Measure, ctx: Ctx) -> i16 {
        let (me, foe) = (self.player(ctx.seat), self.player(1 - ctx.seat));
        let picked = ctx.picked.and_then(|who| match who {
            Who::Unit(uid) => self.unit(uid),
            Who::Hero(_) => None,
        });
        match m {
            Measure::Hand => me.hand.len() as i16,
            Measure::OtherHand => me.hand.len() as i16 - 1,
            Measure::HandGap => (foe.hand.len() as i16 - me.hand.len() as i16).max(0),
            Measure::EnemyHand => foe.hand.len() as i16,
            Measure::Spells => i16::from(me.spells),
            Measure::Played => i16::from(me.played.saturating_sub(1)),
            Measure::Armor => me.armor,
            Measure::Health => me.health,
            Measure::Missing => HEALTH - me.health,
            Measure::HeroAttack => self.swing(ctx.seat),
            Measure::Weapon if me.armed() => me.weapon.attack + me.edge,
            Measure::Weapon => 0,
            Measure::Durability => me.weapon.durability,
            Measure::EnemyDurability => foe.weapon.durability,
            Measure::Secrets => me.secrets.len() as i16,
            Measure::PickedAttack => ctx.picked.map_or(0, |who| self.might(who)),
            Measure::PickedHealth => picked.map_or(0, |u| u.health),
            Measure::NextAttack | Measure::NextHealth => {
                let Some((s, i)) = self.find(ctx.this) else {
                    return 0;
                };
                [i.wrapping_sub(1), i + 1]
                    .into_iter()
                    .filter_map(|i| Some((i, self.player(s).board.get(i)?)))
                    .map(|(i, u)| match m {
                        Measure::NextAttack => self.power(s, i),
                        _ => u.health,
                    })
                    .sum()
            }
            Measure::PickedDead => i16::from(!picked.is_some_and(Unit::alive)),
        }
    }

    fn ready(&self, seat: u8, slot: usize) -> bool {
        let u = &self.player(seat).board[slot];
        !u.frozen
            && !u.has(Keys::ROOTED)
            && u.swings < 1 + u8::from(u.has(Keys::FLURRY))
            && (!u.fresh || u.has(Keys::RUSH | Keys::CHARGE))
            && self.power(seat, slot) > 0
    }

    fn hero_ready(&self, seat: u8) -> bool {
        let p = self.player(seat);
        let twice = p.armed() && self.lib[p.weapon.def].keys.contains(Keys::FLURRY);
        !p.frozen && p.swings < 1 + u8::from(twice) && self.swing(seat) > 0
    }

    // Whether anything about this card depends on who stands next to it.
    fn nearby(&self, id: CardId) -> bool {
        self.lib[id].nearby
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
                    Offer::Cards(cards, _) | Offer::Deck(cards) => cards.len(),
                    Offer::Aims(aims, ..) => aims.len(),
                    Offer::Modes(modes, _) => {
                        // Skip what has nothing to aim at, if anything is left.
                        let spell = self.lib[me.power].kind != Kind::Unit;
                        let open = |m: &Mode| {
                            m.aim
                                .is_none_or(|f| self.aims(seat, f, spell).next().is_some())
                        };
                        let any = modes.iter().any(open);
                        return out.extend(
                            (0..modes.len())
                                .filter(|&i| !any || open(&modes[i]))
                                .map(|i| Action::Pick(i as u8)),
                        );
                    }
                };
                return out.extend((0..n as u8).map(Action::Pick));
            }
            Phase::Main => (),
        }
        let lined = me.board.iter().any(|u| u.texts().any(|id| self.nearby(id)));
        for (i, card) in me.hand.iter().enumerate() {
            let def = &self.lib[card.def];
            if self.price(seat, card) > me.mana
                || (def.kind == Kind::Unit && me.board.full())
                || (def.trap.is_some()
                    && (me.secrets.full() || me.secrets.iter().any(|s| s.def == card.def)))
            {
                continue;
            }
            // Where a unit stands is a choice only when it can matter. The end
            // of the line comes first, as the natural place.
            let end = me.board.len() as u8;
            let start = if def.kind == Kind::Unit && (lined || def.nearby) {
                0
            } else {
                end
            };
            let i = i as u8;
            let before = out.len();
            let aim = def.aim.filter(|_| !def.combo || me.played > 0);
            if let Some(aim) = aim {
                for who in self.aims(seat, aim, def.kind == Kind::Spell) {
                    out.extend((start..=end).rev().map(|at| Action::Play(i, Some(who), at)));
                }
            }
            // A unit can still enter play when its effect has nothing to hit.
            if out.len() == before && (aim.is_none() || def.kind != Kind::Spell) {
                out.extend((start..=end).rev().map(|at| Action::Play(i, None, at)));
            }
        }
        let power = &self.lib[me.power];
        if !me.powered && me.mana >= power.cost {
            match power.aim {
                Some(aim) => {
                    let aims = self.aims(seat, aim, true);
                    out.extend(aims.map(|who| Action::Power(Some(who))));
                }
                None => out.push(Action::Power(None)),
            }
        }
        let walls = foe.walls();
        let mut attack = |from: Who, hero: bool| {
            for t in foe.board.iter() {
                if !t.has(Keys::STEALTH | Keys::IMMUNE) && (!walls || t.has(Keys::GUARD)) {
                    out.push(Action::Attack(from, Who::Unit(t.uid)));
                }
            }
            if hero && !walls && !foe.immune {
                out.push(Action::Attack(from, Who::Hero(1 - seat)));
            }
        };
        for (slot, unit) in me.board.iter().enumerate() {
            if self.ready(seat, slot) {
                attack(Who::Unit(unit.uid), !unit.fresh || unit.has(Keys::CHARGE));
            }
        }
        if self.hero_ready(seat) {
            attack(Who::Hero(seat), true);
        }
        out.push(Action::End);
    }
}
