//! What a hand is worth. Cards score from the highest to the lowest, and shells
//! act from left to right, first for each card and then for the whole hand.
//! Nothing here depends on luck, so a score can be known before it is played.
use super::{cards::*, *};

/// A shell as it acts right now, after its neighbors have had their say.
#[derive(Clone, Copy)]
struct Slot {
    effects: &'static [Effect],
    /// Whose growth it reads. A copy never grows.
    owner: u8,
    times: u8,
}

/// Everything about a position that stays the same whichever cards you pick.
pub struct Scene<'a> {
    run: &'a Run,
    pub rules: Rules,
    slots: [Option<Slot>; SHELF],
    /// The moments some shell waits for, one bit each.
    moments: u16,
    coated: u32,
    guest: Option<&'static Guest>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    pub kind: Kind,
    /// The played cards that count.
    pub scoring: u16,
    pub points: f64,
    pub mult: f64,
    pub pearls: i16,
    pub grown: [f32; SHELF],
}
impl Tally {
    pub fn total(&self) -> f64 {
        (self.points * self.mult).floor()
    }
}

/// The hand a set of cards makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    pub kind: Kind,
    pub scoring: u16,
    /// One bit for each kind it contains.
    pub contains: u16,
}

/// Whether a card counts as a suit.
pub fn wears(card: Card, suit: Suit, rules: Rules) -> bool {
    card.coat == Coat::Foamy
        || card.suit == suit
        || rules.blend && card.suit as u8 / 2 == suit as u8 / 2
}

/// `hand` is sorted from high to low.
pub fn made(hand: &[Card], cards: u16, rules: Rules) -> Made {
    let need = if rules.short { 4 } else { 5 };
    let mut contains = 1 << Kind::High as u16;
    let mut kind = Kind::High;
    // Groups of equal rank are neighbors in a sorted hand.
    let mut groups = [(0u16, 0u32); 5];
    let mut n = 0;
    let mut last = 0;
    for i in places(cards) {
        if hand[i].rank != last {
            last = hand[i].rank;
            n += 1;
        }
        groups[n - 1].0 |= 1 << i;
        groups[n - 1].1 += 1;
    }
    let groups = &groups[..n];
    let mut scoring = groups[0].0;
    let mut found = |k: Kind, mask: u16| {
        contains |= 1 << k as u16;
        if k > kind {
            kind = k;
            scoring = mask;
        }
    };
    let (mut pairs, mut both, mut three) = (0, 0, false);
    for &(mask, count) in groups.iter().filter(|g| g.1 >= 2) {
        pairs += 1;
        both |= mask;
        three |= count >= 3;
        found(Kind::Pair, mask);
        if count >= 3 {
            found(Kind::Three, mask);
        }
        if count >= 4 {
            found(Kind::Four, mask);
        }
        if count >= 5 {
            found(Kind::Five, mask);
        }
    }
    if pairs == 2 {
        found(Kind::TwoPair, both);
        if three {
            found(Kind::FullHouse, both);
        }
    }
    if cards.count_ones() >= need {
        let straight = straight(hand, groups, need as usize, rules.skips);
        let flush = SUITS.iter().find_map(|&suit| {
            let mask = (places(cards).filter(|&i| wears(hand[i], suit, rules)))
                .fold(0u16, |mask, i| mask | 1 << i);
            (mask.count_ones() >= need).then_some(mask)
        });
        if let Some(mask) = straight {
            found(Kind::Straight, mask);
        }
        if let Some(mask) = flush {
            found(Kind::Flush, mask);
        }
        if let (Some(a), Some(b)) = (straight, flush) {
            found(Kind::StraightFlush, a | b);
        }
    }
    if rules.every {
        scoring = cards;
    }
    Made {
        kind,
        scoring,
        contains,
    }
}

/// The longest run of ranks, if it is long enough. An ace is high or low.
fn straight(hand: &[Card], groups: &[(u16, u32)], need: usize, skips: bool) -> Option<u16> {
    if groups.len() < need {
        return None;
    }
    let step = if skips { 2 } else { 1 };
    let rank = |g: &(u16, u32)| hand[g.0.trailing_zeros() as usize].rank;
    let run = |groups: &mut dyn Iterator<Item = (u8, u16)>| {
        let (mut n, mut mask, mut last) = (0, 0u16, 0u8);
        let mut best = None;
        for (rank, cards) in groups {
            if n > 0 && last - rank <= step {
                n += 1;
                mask |= cards;
            } else {
                (n, mask) = (1, cards);
            }
            last = rank;
            if n >= need {
                best = Some(mask);
            }
        }
        best
    };
    let high = run(&mut groups.iter().map(|g| (rank(g), g.0)));
    if high.is_some() || rank(&groups[0]) != 14 {
        return high;
    }
    let ace = groups[0].0;
    let low = groups[1..].iter().map(|g| (rank(g), g.0));
    run(&mut low.chain([(1, ace)]))
}

impl Run {
    /// A card the guest has made worthless. It still helps to form a hand.
    pub fn blank(&self, card: Card) -> bool {
        self.visitor().is_some_and(|g| {
            g.inks && card.suit == self.ink || g.courts && Ranks::COURT.has(card.rank)
        })
    }

    pub fn scene(&self) -> Scene<'_> {
        let shelf = &self.shelf;
        let link = |i: usize| self.shell(i).link;
        let open = |i: usize| self.pinched != Some(i as u8);
        let mut slots = [None; SHELF];
        let mut coated = false;
        let mut moments = 0;
        for i in (0..shelf.len()).filter(|&i| open(i)) {
            // Follow copies to the shell that really acts.
            let mut at = i;
            let mut hops = 0;
            while let Some(to) = match link(at) {
                Some(Link::Right) => Some(at + 1),
                Some(Link::First) => Some(0),
                _ => None,
            } {
                at = to;
                hops += 1;
                if at >= shelf.len() || hops > SHELF {
                    break;
                }
            }
            if at >= shelf.len() || hops > SHELF {
                continue;
            }
            let double = i > 0 && link(i - 1) == Some(Link::Double) && open(i - 1);
            let effects = &self.shell(at).effects[..];
            coated |= effects.iter().any(|e| e.per == Some(Count::Coated));
            moments |= effects.iter().fold(0, |m, e| m | 1 << e.when as u16);
            slots[i] = Some(Slot {
                effects,
                owner: at as u8,
                times: 1 + u8::from(double),
            });
        }
        let coated = if coated {
            self.owned().filter(|c| c.coat != Coat::None).count() as u32
        } else {
            0
        };
        Scene {
            run: self,
            rules: self.rules(),
            slots,
            moments,
            coated,
            guest: self.visitor(),
        }
    }
}

/// The score so far, and who hears about it.
struct Meter<'a, L> {
    tally: Tally,
    contains: u16,
    played: u32,
    log: &'a mut L,
}

impl Scene<'_> {
    pub(super) fn count(&self, per: Count, kind: Option<Kind>) -> f64 {
        let run = self.run;
        match per {
            Count::Shells => run.shelf.len() as f64,
            Count::Gaps => (SHELF - run.shelf.len() + 1) as f64,
            Count::FivePearls => f64::from(run.pearls.max(0) / 5),
            Count::Discards => run.discards.into(),
            Count::Deck => run.deck.len() as f64,
            Count::Coated => self.coated.into(),
            Count::Level => kind.map_or(1., |k| run.levels[k as usize].into()),
        }
    }

    /// Whether a shell cares about this card.
    fn suits(&self, t: &Test, card: Card, first: bool) -> bool {
        t.suit.is_none_or(|s| wears(card, s, self.rules))
            && t.ranks.is_none_or(|r| r.has(card.rank))
            && (!t.coated || card.coat != Coat::None)
            && (!t.first || first)
    }
    /// The conditions that do not depend on a card.
    fn holds<L>(&self, t: &Test, m: &Meter<L>) -> bool {
        t.contains.is_none_or(|k| m.contains & 1 << k as u16 != 0)
            && t.max_cards.is_none_or(|n| m.played <= n.into())
            && t.min_cards.is_none_or(|n| m.played >= n.into())
            && (!t.last_hand || self.run.hands == 1)
            && (!t.no_discards || self.run.discards == 0)
            && (!t.fresh || self.run.used & 1 << m.tally.kind as u16 == 0)
    }

    /// Everything that happens at one moment, shell by shell.
    fn fire<L: Log>(&self, when: When, card: Option<(Card, bool)>, m: &mut Meter<L>) {
        if self.moments & 1 << when as u16 == 0 {
            return;
        }
        for (i, slot) in self.slots.iter().enumerate() {
            let Some(slot) = slot else { continue };
            for e in slot.effects.iter().filter(|e| e.when == when) {
                let fits = card.is_none_or(|(c, first)| self.suits(&e.test, c, first));
                if !fits || !self.holds(&e.test, m) {
                    continue;
                }
                for _ in 0..slot.times {
                    self.act(i, slot, e, card.map(|c| c.0), m);
                }
            }
        }
    }

    fn act<L: Log>(&self, i: usize, slot: &Slot, e: &Effect, card: Option<Card>, m: &mut Meter<L>) {
        let owner = usize::from(slot.owner);
        let per = e.per.map(|per| self.count(per, Some(m.tally.kind)));
        let amount = |a: Amount, m: &Meter<L>| match a {
            Amount::Fixed(n) => n,
            Amount::Word(Word::Grown) => {
                f64::from(self.run.shelf[owner].grown + m.tally.grown[owner])
            }
        };
        let t = &mut m.tally;
        let (act, n) = match e.act {
            Act::Points(a) => {
                let n = amount(a, m) * per.unwrap_or(1.);
                m.tally.points += n;
                (Gain::Points, n)
            }
            Act::Mult(a) => {
                let n = amount(a, m) * per.unwrap_or(1.);
                m.tally.mult += n;
                (Gain::Mult, n)
            }
            Act::Times(a) => {
                let n = amount(a, m);
                let n = per.map_or(n, |per| 1. + per * n);
                m.tally.mult *= n;
                (Gain::Times, n)
            }
            Act::Pearls(n) => {
                t.pearls += n;
                (Gain::Pearls, n.into())
            }
            Act::Grow(n) if owner == i => {
                t.grown[i] += n as f32;
                (Gain::Grow, n)
            }
            _ => return,
        };
        // Nothing to see, such as a bonus for discards without any left.
        if n == 0. || act == Gain::Times && n == 1. {
            return;
        }
        let (points, mult) = (m.tally.points, m.tally.mult);
        m.log.note(|| Event::Gain {
            shell: Some(i as u8),
            on: card.map(|c| c.id),
            act,
            n,
            points,
            mult,
        });
        if act == Gain::Mult && e.when != When::Mult {
            self.react(i, m);
        }
    }

    /// Other shells answer when one of them adds mult.
    fn react<L: Log>(&self, from: usize, m: &mut Meter<L>) {
        if self.moments & 1 << When::Mult as u16 == 0 {
            return;
        }
        for (i, slot) in self.slots.iter().enumerate().filter(|(i, _)| *i != from) {
            let Some(slot) = slot else { continue };
            for e in slot.effects.iter().filter(|e| e.when == When::Mult) {
                if self.holds(&e.test, m) {
                    for _ in 0..slot.times {
                        self.act(i, slot, e, None, m);
                    }
                }
            }
        }
    }

    pub fn tally(&self, cards: u16, log: &mut impl Log) -> Tally {
        let made = made(&self.run.hand, cards, self.rules);
        self.score(&self.run.hand, cards, made, log)
    }

    /// The hand may be imagined, as the AI does to judge a set of shells.
    pub fn score(&self, hand: &[Card], cards: u16, made: Made, log: &mut impl Log) -> Tally {
        let worth = &self.run.lib.worth[made.kind as usize];
        let stars = f64::from(self.run.levels[made.kind as usize] - 1);
        let half = if self.guest.is_some_and(|g| g.halves) {
            0.5
        } else {
            1.
        };
        let mut m = Meter {
            tally: Tally {
                kind: made.kind,
                scoring: made.scoring,
                points: (half * (worth.points + stars * worth.star.0)).ceil(),
                mult: (half * (worth.mult + stars * worth.star.1)).ceil(),
                ..Tally::default()
            },
            contains: made.contains,
            played: cards.count_ones(),
            log,
        };
        let (points, mult) = (m.tally.points, m.tally.mult);
        let ids = |mask| places(mask).map(|i| hand[i].id).collect();
        m.log.note(|| Event::Hand {
            kind: made.kind,
            cards: ids(cards),
            scoring: ids(made.scoring),
            points,
            mult,
        });
        self.fire(When::Hand, None, &mut m);
        let mut first = true;
        for i in places(made.scoring) {
            let card = hand[i];
            if self.run.blank(card) {
                continue;
            }
            let repeats = self.repeats(card, first, &m);
            for again in 0..=repeats {
                if again > 0 {
                    let (points, mult) = (m.tally.points, m.tally.mult);
                    m.log.note(|| Event::Gain {
                        shell: None,
                        on: Some(card.id),
                        act: Gain::Again,
                        n: 1.,
                        points,
                        mult,
                    });
                }
                self.card(card, &mut m);
                self.fire(When::Card, Some((card, first)), &mut m);
            }
            first = false;
        }
        for (i, &card) in hand.iter().enumerate() {
            if cards & 1 << i != 0 || self.run.blank(card) {
                continue;
            }
            if card.coat == Coat::Anchor {
                self.gain(card, Gain::Times, ANCHOR, &mut m);
            }
            self.fire(When::Held, Some((card, false)), &mut m);
        }
        self.fire(When::Total, None, &mut m);
        m.tally
    }

    fn repeats<L>(&self, card: Card, first: bool, m: &Meter<L>) -> u8 {
        let mut n = u8::from(card.coat == Coat::Echo);
        for slot in self.slots.iter().flatten() {
            for e in slot.effects.iter().filter(|e| e.when == When::Card) {
                if let Act::Again(more) = e.act
                    && self.suits(&e.test, card, first)
                    && self.holds(&e.test, m)
                {
                    n += more * slot.times;
                }
            }
        }
        n
    }

    fn card<L: Log>(&self, card: Card, m: &mut Meter<L>) {
        let points = match card.rank {
            14 => 11.,
            11.. => 10.,
            n => n.into(),
        };
        self.gain(card, Gain::Points, points, m);
        match card.coat {
            Coat::Sandy => self.gain(card, Gain::Points, SANDY, m),
            Coat::Coral => self.gain(card, Gain::Mult, CORAL, m),
            Coat::Glass => self.gain(card, Gain::Times, GLASS, m),
            _ => {}
        }
    }
    fn gain<L: Log>(&self, card: Card, act: Gain, n: f64, m: &mut Meter<L>) {
        match act {
            Gain::Points => m.tally.points += n,
            Gain::Mult => m.tally.mult += n,
            _ => m.tally.mult *= n,
        }
        let (points, mult) = (m.tally.points, m.tally.mult);
        m.log.note(|| Event::Gain {
            shell: None,
            on: Some(card.id),
            act,
            n,
            points,
            mult,
        });
    }

    /// What the shells make of a discarded card.
    pub(super) fn discarded(
        &self,
        card: Card,
        pearls: &mut i16,
        grown: &mut [f32; SHELF],
        log: &mut impl Log,
    ) {
        if self.run.blank(card) {
            return;
        }
        let mut m = Meter {
            tally: Tally::default(),
            contains: 0,
            played: 0,
            log,
        };
        self.fire(When::Discard, Some((card, false)), &mut m);
        *pearls += m.tally.pearls;
        for (sum, grown) in grown.iter_mut().zip(m.tally.grown) {
            *sum += grown;
        }
    }
}
