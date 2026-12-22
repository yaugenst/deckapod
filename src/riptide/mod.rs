//! A duel with answers. Spells wait on a stack until both players have let them
//! through, creatures block, and lands pay for everything. Position, rules and
//! card data are separate: `cards` defines what a card says, `rules` resolves
//! it and `brain` plays it.
pub mod arena;
mod brain;
mod cards;
#[cfg(not(target_arch = "wasm32"))]
pub mod lab;
mod rules;
pub mod table;
#[cfg(test)]
mod tests;
mod text;
#[cfg(target_arch = "wasm32")]
pub mod web;

use crate::{dice::Dice, list::List};
use cards::{CardId, DECK, Def, Filter, Keys, Kind, LANDS, Library, Side, What, When};
use rand::seq::SliceRandom;
use serde::{Serialize, Serializer};

pub const LIFE: i16 = 20;
/// More than this and you discard at the end of your turn.
pub const HAND: usize = 7;
const HELD: usize = 16;
const FIELD: usize = 20;
const STACK: usize = 12;
/// A match this long is a draw. An empty deck ends nearly all of them sooner.
pub const TURNS: u16 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    Player(u8),
    /// Something on the table.
    Card(u16),
    /// Something on the stack.
    Item(u16),
    /// A card in a graveyard. Two copies are the same to everybody.
    Buried(CardId),
}
impl Default for Who {
    fn default() -> Self {
        Self::Player(0)
    }
}
impl Serialize for Who {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Player(seat) => s.collect_str(&format_args!("h{seat}")),
            Self::Card(uid) => s.collect_str(&format_args!("u{uid}")),
            Self::Item(uid) => s.collect_str(&format_args!("s{uid}")),
            Self::Buried(def) => s.collect_str(&format_args!("g{}", def.0)),
        }
    }
}

/// The first and the second thing a card aims at.
pub type Aims = [Option<Who>; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Keep,
    /// A new hand with one card less.
    Again,
    /// Hand positions.
    Land(u8),
    Cast(u8, Aims),
    /// An ability of something on the table.
    Use(u16, Aims),
    /// Attackers and blockers are named one at a time, in the order they stand.
    Attack(u16),
    Block(u16, u16),
    /// Answer a pending choice.
    Pick(u8),
    /// Let it happen, or go on to what comes next.
    Pass,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub def: CardId,
    /// The other player has seen it go there.
    pub known: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Boost {
    power: i16,
    toughness: i16,
    keys: Keys,
}

/// A creature or an enchantment on the table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Perm {
    pub uid: u16,
    pub def: CardId,
    pub damage: i16,
    /// Counters that stay.
    pub grown: i16,
    power: i16,
    toughness: i16,
    keys: Keys,
    /// Until the end of the turn.
    brief: Boost,
    /// What others lend it. `Riptide::refresh` keeps this current.
    lent: Boost,
    pub held: bool,
    pub tapped: bool,
    /// Arrived since its side's last turn began.
    pub fresh: bool,
    pub frozen: bool,
    pub attacking: bool,
    /// Something blocked it, even if that is gone by now.
    pub blocked: bool,
    /// The attacker it blocks. Zero for none.
    pub blocks: u16,
    /// The creature an enchantment sits on. Zero for none.
    pub host: u16,
    /// Dealt damage by something that kills whatever it touches.
    doomed: bool,
}
impl Perm {
    fn new(uid: u16, def: CardId, card: &Def) -> Self {
        Self {
            uid,
            def,
            power: card.body[0],
            toughness: card.body[1],
            keys: card.keys,
            fresh: true,
            ..Self::default()
        }
    }
    pub fn power(&self) -> i16 {
        self.power + self.grown + self.brief.power + self.lent.power
    }
    pub fn toughness(&self) -> i16 {
        self.toughness + self.grown + self.brief.toughness + self.lent.toughness
    }
    /// How much more damage it takes.
    pub fn left(&self) -> i16 {
        self.toughness() - self.damage
    }
    pub fn abilities(&self) -> Keys {
        self.keys | self.brief.keys | self.lent.keys
    }
    /// At least one of these.
    pub fn has(&self, keys: Keys) -> bool {
        self.abilities().intersects(keys)
    }
    pub fn creature(&self) -> bool {
        self.toughness > 0
    }
    pub fn may_attack(&self) -> bool {
        self.creature()
            && !self.tapped
            && !self.held
            && !self.attacking
            && (!self.fresh || self.has(Keys::HASTE))
            && !self.has(Keys::DEFENDER)
            && self.power() > 0
    }
    pub fn may_block(&self, attacker: &Self) -> bool {
        self.creature()
            && !self.tapped
            && !self.held
            && self.blocks == 0
            && !attacker.has(Keys::UNBLOCKABLE)
            && (!attacker.has(Keys::FLYING) || self.has(Keys::FLYING | Keys::REACH))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Player {
    pub life: i16,
    /// How many of each land, and how many of them can still give mana.
    pub lands: [u8; LANDS],
    pub open: [u8; LANDS],
    /// It has played its land this turn.
    pub landed: bool,
    pub field: List<Perm, FIELD>,
    pub hand: List<Card, HELD>,
    /// The next card is the last one.
    pub deck: List<CardId, DECK>,
    pub grave: List<CardId, 48>,
    /// How many cards on top and at the bottom of the deck its owner has seen.
    top: u8,
    sunk: u8,
    pub again: u8,
    /// It had to draw from an empty deck.
    dry: bool,
}
impl Player {
    pub fn mana(&self) -> u8 {
        self.open.iter().sum()
    }
    pub fn land(&self) -> u8 {
        self.lands.iter().sum()
    }
    pub fn creatures(&self) -> impl Iterator<Item = &Perm> {
        self.field.iter().filter(|p| p.creature())
    }
}

/// A spell or an ability that has not happened yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub uid: u16,
    pub seat: u8,
    pub def: CardId,
    /// Which ability of the card. None for the card itself.
    pub ability: Option<u8>,
    /// The permanent it comes from.
    pub this: u16,
    pub aims: Aims,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Opening,
    Main,
    /// Naming attackers, then a chance to answer.
    Attack,
    Charge,
    /// Naming blockers, then a chance to answer.
    Block,
    Clash,
    /// After combat.
    Late,
    /// The other player's last chance to answer this turn.
    End,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Open,
    Won(u8),
    Draw,
}

/// Something a player has to choose before anything else happens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    None,
    /// Cards from the hand, so many more.
    Discard(u8),
    /// The top card stays or goes to the bottom. Those before it have stayed.
    Scry {
        left: u8,
        kept: u8,
    },
    Sacrifice,
    /// A target for an ability that has just gone off.
    Aim(Item),
}

/// A complete position, including both hands.
#[derive(Clone, Copy, Debug)]
pub struct Riptide {
    pub lib: &'static Library,
    pub players: [Player; 2],
    pub turn: u16,
    /// Whose turn it is.
    pub side: u8,
    pub first: u8,
    pub step: Step,
    pub outcome: Outcome,
    pub stack: List<Item, STACK>,
    /// Abilities that went off and have yet to join the stack.
    waiting: List<Item, STACK>,
    /// What is happening right now, and the effect that comes next.
    running: Option<(Item, u8)>,
    pub choice: Choice,
    chooser: u8,
    /// Somebody is being asked for an answer. `passes` counts who has let it be.
    pub asking: bool,
    pub asked: u8,
    passes: u8,
    /// Attackers and blockers before this place have been decided.
    cursor: u8,
    pub fog: bool,
    uids: u16,
    dice: Dice,
}

/// Something the page can show. Where the other duel has the same event, it has
/// the same name.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Turn {
        seat: u8,
        turn: u16,
    },
    Draw {
        seat: u8,
        card: Option<CardId>,
    },
    Land {
        seat: u8,
        card: CardId,
    },
    Cast {
        item: Who,
        seat: u8,
        card: CardId,
        aims: Aims,
    },
    /// An ability joined the stack.
    Trigger {
        item: Who,
        seat: u8,
        card: CardId,
        unit: Who,
        aims: Aims,
    },
    Resolve {
        item: Who,
        seat: u8,
        card: CardId,
    },
    /// Everything it aimed at is gone.
    Fizzle {
        item: Who,
        seat: u8,
        card: CardId,
    },
    Counter {
        item: Who,
        seat: u8,
        card: CardId,
    },
    /// Its owner paid to keep it.
    Paid {
        item: Who,
        seat: u8,
        n: u8,
    },
    Summon {
        unit: Who,
        seat: u8,
        card: CardId,
    },
    Damage {
        from: Option<Who>,
        to: Who,
        n: i16,
        combat: bool,
    },
    Heal {
        to: Who,
        n: i16,
    },
    /// Life lost without damage.
    Lose {
        to: Who,
        n: i16,
    },
    Buff {
        unit: Who,
        attack: i16,
        health: i16,
    },
    Death {
        unit: Who,
        card: CardId,
        seat: u8,
    },
    Exile {
        unit: Who,
        card: CardId,
    },
    Return {
        unit: Who,
        card: CardId,
    },
    Discard {
        seat: u8,
        card: CardId,
    },
    Tap {
        unit: Who,
    },
    Freeze {
        unit: Who,
    },
    Attack {
        units: Vec<Who>,
    },
    /// Blockers and the attackers they stop.
    Block {
        pairs: Vec<(Who, Who)>,
    },
    /// A land from the deck.
    Settle {
        seat: u8,
        card: CardId,
    },
    Salvage {
        seat: u8,
        card: CardId,
    },
    Scry {
        seat: u8,
        sunk: bool,
    },
    Fog,
    Shuffle {
        seat: u8,
    },
    Over {
        outcome: Outcome,
    },
}

/// Search plays without a log and pays nothing for it.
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

impl Riptide {
    /// Both players shuffle and draw seven. `first` begins.
    pub fn new(lib: &'static Library, decks: [&[CardId]; 2], first: u8, seed: u64) -> Self {
        let mut game = Self {
            lib,
            players: [Player::default(); 2],
            turn: 0,
            side: first,
            first,
            step: Step::Opening,
            outcome: Outcome::Open,
            stack: List::default(),
            waiting: List::default(),
            running: None,
            choice: Choice::None,
            chooser: 0,
            asking: false,
            asked: 0,
            passes: 0,
            cursor: 0,
            fog: false,
            uids: 0,
            dice: Dice(seed),
        };
        for (player, deck) in game.players.iter_mut().zip(decks) {
            player.life = LIFE;
            for &card in deck {
                player.deck.push(card);
            }
        }
        for seat in 0..2 {
            game.deal(seat, HAND);
        }
        game
    }

    /// Shuffle the hand back and draw a new one.
    fn deal(&mut self, seat: usize, cards: usize) {
        let me = &mut self.players[seat];
        while let Some(card) = me.hand.pop() {
            me.deck.push(card.def);
        }
        me.deck.shuffle(&mut self.dice);
        for _ in 0..cards {
            if let Some(def) = me.deck.pop() {
                me.hand.push(Card { def, known: false });
            }
        }
    }

    pub fn card(&self, id: CardId) -> &'static Def {
        self.lib.card(id)
    }
    /// The player who must decide, or None once it is over.
    pub fn actor(&self) -> Option<u8> {
        match self.step {
            Step::Over => None,
            _ if self.choice != Choice::None => Some(self.chooser),
            _ if self.asking => Some(self.asked),
            Step::Block => Some(1 - self.side),
            _ => Some(self.side),
        }
    }
    pub fn find(&self, uid: u16) -> Option<(usize, &Perm)> {
        (0..2).find_map(|seat| {
            let found = self.players[seat].field.iter().find(|p| p.uid == uid)?;
            Some((seat, found))
        })
    }
    fn find_mut(&mut self, uid: u16) -> Option<&mut Perm> {
        let [a, b] = &mut self.players;
        a.field
            .iter_mut()
            .chain(b.field.iter_mut())
            .find(|p| p.uid == uid)
    }
    /// What an item on the stack does.
    pub fn effects(&self, item: &Item) -> &'static [cards::Effect] {
        let def = self.card(item.def);
        item.ability
            .map_or(&def.effects, |i| &def.abilities[usize::from(i)].effects)
    }
    fn aims(&self, item: &Item) -> &'static [Filter] {
        let def = self.card(item.def);
        item.ability
            .map_or(&def.aims, |i| &def.abilities[usize::from(i)].aims)
    }

    /// Whether a creature on the table fits a filter, seen from `seat`.
    fn fits(&self, f: &Filter, seat: usize, this: u16, owner: usize, p: &Perm) -> bool {
        let kind = match f.what {
            What::Creature | What::Any => p.creature(),
            What::Enchantment => !p.creature(),
            _ => false,
        };
        kind && match f.side {
            Some(Side::Yours) => owner == seat,
            Some(Side::Theirs) => owner != seat,
            None => true,
        } && !(f.other && p.uid == this)
            && p.abilities().contains(f.with)
            && !p.has(f.without)
            && (!f.fighting || p.attacking || p.blocks != 0)
            && f.max_power.is_none_or(|n| p.power() <= n)
            && f.min_power.is_none_or(|n| p.power() >= n)
    }
    /// Whether `who` may be aimed at right now.
    fn may_aim(&self, f: &Filter, seat: usize, this: u16, who: Who) -> bool {
        match who {
            Who::Player(p) => {
                let fits = match f.side {
                    Some(Side::Yours) => usize::from(p) == seat,
                    Some(Side::Theirs) => usize::from(p) != seat,
                    None => true,
                };
                matches!(f.what, What::Any | What::Player) && fits
            }
            Who::Card(uid) => self.find(uid).is_some_and(|(owner, p)| {
                self.fits(f, seat, this, owner, p) && (owner == seat || !p.has(Keys::HEXPROOF))
            }),
            Who::Item(uid) => {
                let found = self.stack.iter().find(|i| i.uid == uid);
                f.what == What::Spell
                    && found.is_some_and(|i| {
                        i.ability.is_none() && f.kind.is_none_or(|k| self.card(i.def).kind == k)
                    })
            }
            Who::Buried(def) => {
                f.what == What::Buried
                    && self.card(def).kind == Kind::Creature
                    && self.players[seat].grave.contains(&def)
            }
        }
    }
    fn options(&self, f: &Filter, seat: usize, this: u16, out: &mut List<Who, 48>) {
        let mut offer = |who| {
            if self.may_aim(f, seat, this, who) && !out.contains(&who) {
                out.push(who);
            }
        };
        match f.what {
            What::Spell => self.stack.iter().for_each(|i| offer(Who::Item(i.uid))),
            What::Buried => {
                (self.players[seat].grave.iter()).for_each(|&def| offer(Who::Buried(def)));
            }
            _ => {
                for player in &self.players {
                    (player.field.iter()).for_each(|p| offer(Who::Card(p.uid)));
                }
                offer(Who::Player(0));
                offer(Who::Player(1));
            }
        }
    }
    /// Every way to aim. A card that aims at nothing has one.
    fn aimings(&self, filters: &[Filter], seat: usize, this: u16, mut each: impl FnMut(Aims)) {
        match filters {
            [] => each([None; 2]),
            [f] => {
                let mut one = List::default();
                self.options(f, seat, this, &mut one);
                one.iter().for_each(|&a| each([Some(a), None]));
            }
            [f, g, ..] => {
                let (mut one, mut two) = (List::default(), List::default());
                self.options(f, seat, this, &mut one);
                self.options(g, seat, this, &mut two);
                for &a in one.iter() {
                    for &b in two.iter().filter(|&&b| a != b) {
                        each([Some(a), Some(b)]);
                    }
                }
            }
        }
    }

    /// Every legal move of whoever must decide.
    pub fn actions(&self, out: &mut Vec<Action>) {
        out.clear();
        let Some(seat) = self.actor() else { return };
        let me = usize::from(seat);
        match self.choice {
            Choice::None => {}
            Choice::Discard(_) => return self.each_card(me, |i, _| out.push(Action::Pick(i))),
            Choice::Scry { .. } => return out.extend([Action::Pick(0), Action::Pick(1)]),
            Choice::Sacrifice => {
                let field = self.players[me].field.iter().enumerate();
                let creatures = field.filter(|(_, p)| p.creature());
                return out.extend(creatures.map(|(i, _)| Action::Pick(i as u8)));
            }
            Choice::Aim(item) => {
                let mut options = List::default();
                self.options(&self.aims(&item)[0], me, item.this, &mut options);
                return out.extend((0..options.len()).map(|i| Action::Pick(i as u8)));
            }
        }
        match self.step {
            Step::Over => {}
            Step::Opening => {
                out.push(Action::Keep);
                if self.players[me].again < 2 {
                    out.push(Action::Again);
                }
            }
            _ if self.asking => {
                out.push(Action::Pass);
                self.answers(me, false, &mut |action| out.push(action));
            }
            Step::Attack => {
                out.push(Action::Pass);
                let field = self.players[me].field.iter().enumerate();
                let rest = field.skip(self.cursor.into());
                out.extend(
                    rest.filter(|(_, p)| p.may_attack())
                        .map(|(_, p)| Action::Attack(p.uid)),
                );
            }
            Step::Block => {
                out.push(Action::Pass);
                self.blocks(|p, a| out.push(Action::Block(p.uid, a.uid)));
            }
            Step::Main | Step::Late | Step::Charge | Step::Clash | Step::End => {
                out.push(Action::Pass);
                self.answers(me, true, &mut |action| out.push(action));
            }
        }
    }
    /// Every block the defender may still name.
    fn blocks(&self, mut each: impl FnMut(&Perm, &Perm)) {
        let me = usize::from(1 - self.side);
        let rest =
            &self.players[me].field[usize::from(self.cursor).min(self.players[me].field.len())..];
        for (i, p) in rest.iter().enumerate() {
            for a in self.players[1 - me].field.iter().filter(|a| a.attacking) {
                // One alone does not stop a creature with menace.
                let enough = !a.has(Keys::MENACE)
                    || self.players[me].field.iter().any(|q| q.blocks == a.uid)
                    || rest[i + 1..].iter().any(|q| q.may_block(a));
                if p.may_block(a) && enough {
                    each(p, a);
                }
            }
        }
    }
    /// Hand positions, with copies of one card only once.
    fn each_card(&self, seat: usize, mut each: impl FnMut(u8, &'static Def)) {
        let hand = &self.players[seat].hand;
        for (i, card) in hand.iter().enumerate() {
            if !hand[..i].iter().any(|c| c.def == card.def) {
                each(i as u8, self.card(card.def));
            }
        }
    }
    /// Cards to play and abilities to use. `calm` is a main phase of your own
    /// with nothing on the stack.
    fn answers(&self, me: usize, calm: bool, each: &mut impl FnMut(Action)) {
        if self.stack.full() {
            return;
        }
        let player = &self.players[me];
        self.each_card(me, |i, card| {
            if card.kind == Kind::Land {
                if calm && !player.landed {
                    each(Action::Land(i));
                }
            } else if (calm || card.quick())
                && self.affords(me, &card.cost)
                && (card.is_spell() || !player.field.full())
            {
                self.aimings(&card.aims, me, 0, |aims| each(Action::Cast(i, aims)));
            }
        });
        for p in player.field.iter() {
            if let Some((_, ability)) = self.usable(me, p) {
                self.aimings(&ability.aims, me, p.uid, |aims| {
                    // Something that is given up is gone before it could be hit.
                    if !(ability.sacrifice && aims.contains(&Some(Who::Card(p.uid)))) {
                        each(Action::Use(p.uid, aims));
                    }
                });
            }
        }
    }
    /// Whether a player could do anything but let it be.
    fn able(&self, me: usize, calm: bool) -> bool {
        let mut any = false;
        self.answers(me, calm, &mut |_| any = true);
        any
    }
    /// The ability a player can use on this permanent now.
    fn usable(&self, seat: usize, p: &Perm) -> Option<(u8, &'static cards::Ability)> {
        let abilities = &self.card(p.def).abilities;
        let at = abilities.iter().position(|a| a.when == When::Use)?;
        let ability = &abilities[at];
        let able = !ability.tap || !p.tapped && (!p.fresh || p.has(Keys::HASTE));
        (able && self.affords(seat, &ability.cost)).then_some((at as u8, ability))
    }

    fn affords(&self, seat: usize, cost: &cards::Cost) -> bool {
        let open = &self.players[seat].open;
        let sum: u8 = open.iter().sum();
        sum >= cost.total() && self.split(open, cost).is_some()
    }
    /// Which lands pay for the colored part.
    fn split(&self, open: &[u8; LANDS], cost: &cards::Cost) -> Option<[u8; LANDS]> {
        let mut used = [0; LANDS];
        for c in cost.colors() {
            let mut need = cost.pips[c];
            // Lands of one color first, they are the least use elsewhere.
            for single in [true, false] {
                for land in 0..self.lib.lands.len() {
                    let gives = self.lib.gives[land];
                    if need > 0 && gives & 1 << c != 0 && (gives.count_ones() == 1) == single {
                        let n = need.min(open[land] - used[land]);
                        used[land] += n;
                        need -= n;
                    }
                }
            }
            if need > 0 {
                return None;
            }
        }
        Some(used)
    }
    /// Pay, and keep the lands that leave the most cards in hand castable.
    fn pay(&mut self, seat: usize, cost: &cards::Cost) {
        let mut open = self.players[seat].open;
        let used = self.split(&open, cost).unwrap_or_default();
        for (have, n) in open.iter_mut().zip(used) {
            *have -= n;
        }
        for _ in 0..cost.any {
            let worth = |land: usize| {
                let mut left = open;
                left[land] -= 1;
                let hand = self.players[seat].hand.iter().filter(|c| {
                    let card = self.card(c.def);
                    card.kind != Kind::Land
                        && left.iter().sum::<u8>() >= card.cost.total()
                        && self.split(&left, &card.cost).is_some()
                });
                let single = self.lib.gives[land].count_ones() == 1;
                (hand.count(), single, left[land])
            };
            let best = (0..self.lib.lands.len())
                .filter(|&l| open[l] > 0)
                .max_by_key(|&l| worth(l));
            let Some(best) = best else { break };
            open[best] -= 1;
        }
        self.players[seat].open = open;
    }
}
