//! One draw of zero to three cards, then a heads-up showdown without betting.
//! Rules: https://www.pagat.com/poker/variants/5draw.html
//! Hand ordering: https://www.pagat.com/poker/rules/ranking.html
use super::{Card, Deal, Game, Pile, ResultRow, codes};
use std::cmp::{Ordering, Reverse};

pub(super) struct Draw {
    pub hand: [Card; 5],
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
enum Category {
    HighCard,
    Pair,
    TwoPair,
    Trips,
    Straight,
    Flush,
    FullHouse,
    Quads,
    StraightFlush,
}
use Category::*;

// Multiplicity first, then rank descending. This puts a full house's triple
// before its pair, and every kicker after the made part of the hand.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
struct Value(Category, [u8; 5]);

fn high(c: Card) -> u8 {
    if c.rank == 1 { 14 } else { c.rank }
}

fn evaluate(hand: [Card; 5]) -> Value {
    let mut ranks = hand.map(high);
    let mut count = [0u8; 15];
    for r in ranks {
        count[r as usize] += 1;
    }
    ranks.sort_unstable_by_key(|&r| Reverse((count[r as usize], r)));
    let category = match (count[ranks[0] as usize], count[ranks[3] as usize]) {
        (4, _) => Quads,
        (3, 2) => FullHouse,
        (3, _) => Trips,
        (2, 2) => TwoPair,
        (2, _) => Pair,
        _ => {
            if ranks == [14, 5, 4, 3, 2] {
                ranks = [5, 4, 3, 2, 1];
            }
            let straight = ranks[0] - ranks[4] == 4;
            let flush = hand.iter().all(|c| c.suit == hand[0].suit);
            match (straight, flush) {
                (true, true) => StraightFlush,
                (true, false) => Straight,
                (false, true) => Flush,
                (false, false) => HighCard,
            }
        }
    };
    Value(category, ranks)
}

pub(super) fn category(hand: [Card; 5]) -> &'static str {
    evaluate(hand).name()
}

impl Value {
    fn name(self) -> &'static str {
        match self.0 {
            HighCard => "High card",
            Pair => "One pair",
            TwoPair => "Two pair",
            Trips => "Three of a kind",
            Straight => "Straight",
            Flush => "Flush",
            FullHouse => "Full house",
            Quads => "Four of a kind",
            StraightFlush if self.1[0] == 14 => "Royal flush",
            StraightFlush => "Straight flush",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Discard(u8);

impl Discard {
    fn contains(self, i: usize) -> bool {
        self.0 & (1 << i) != 0
    }

    fn matching(hand: [Card; 5], test: impl Fn(Card) -> bool) -> Self {
        Self(
            hand.iter()
                .enumerate()
                .fold(0, |mask, (i, &c)| mask | (u8::from(test(c)) << i)),
        )
    }

    fn replace(self, mut hand: [Card; 5], deck: &mut impl Iterator<Item = Card>) -> [Card; 5] {
        for (i, c) in hand.iter_mut().enumerate() {
            if self.contains(i) {
                *c = deck.next().unwrap();
            }
        }
        hand
    }
}

// The opponent knows only its own five cards. Keep a straight or better,
// then repeated ranks. With high card, pursue a flush or open-ended straight
// one card away. Otherwise keep the two highest cards.
fn opponent(hand: [Card; 5]) -> Discard {
    let Value(category, ranks) = evaluate(hand);
    match category {
        Pair | Trips => Discard::matching(hand, |c| high(c) != ranks[0]),
        TwoPair => Discard::matching(hand, |c| high(c) == ranks[4]),
        HighCard => {
            let mut suits = [0; 4];
            for c in hand {
                suits[c.suit as usize] += 1;
            }
            if let Some(suit) = suits.iter().position(|&n| n == 4) {
                Discard::matching(hand, |c| c.suit as usize != suit)
            } else if ranks[0] != 14 && ranks[0] - ranks[3] == 3 {
                Discard::matching(hand, |c| high(c) == ranks[4])
            } else if ranks[1] - ranks[4] == 3 {
                Discard::matching(hand, |c| high(c) == ranks[0])
            } else {
                Discard::matching(hand, |c| high(c) < ranks[1])
            }
        }
        _ => Discard(0),
    }
}

fn cards(hand: impl IntoIterator<Item = Card>) -> String {
    codes(hand).join(" ")
}

impl Game for Draw {
    type Plan = Discard;

    fn plans(&self) -> Vec<(Discard, String, String)> {
        (0u8..32)
            .filter(|mask| mask.count_ones() <= 3)
            .map(|mask| {
                let plan = Discard(mask);
                if mask == 0 {
                    return (plan, "stand".into(), "Stand pat".into());
                }
                let ids = cards(
                    self.hand
                        .iter()
                        .enumerate()
                        .filter_map(|(i, &c)| plan.contains(i).then_some(c)),
                );
                (plan, format!("discard {ids}"), format!("Discard {ids}"))
            })
            .collect()
    }

    fn play(&self, plan: &Discard, unseen: &[Card], trace: bool) -> ResultRow {
        let (initial, rest) = unseen.split_first_chunk::<5>().unwrap();
        let reply = opponent(*initial);
        let mut deck = rest.iter().copied();
        let ours = plan.replace(self.hand, &mut deck);
        let theirs = reply.replace(*initial, &mut deck);
        let (a, b) = (evaluate(ours), evaluate(theirs));
        let (score, result) = match a.cmp(&b) {
            Ordering::Greater => (1., "You win."),
            Ordering::Less => (0., "Opponent wins."),
            Ordering::Equal => (0.5, "Tie."),
        };
        let mut row = ResultRow {
            score,
            ..Default::default()
        };
        if trace {
            row.trace = vec![
                format!(
                    "You drew {} · {} · {}",
                    plan.0.count_ones(),
                    cards(ours),
                    a.name()
                ),
                format!(
                    "Opponent drew {} · {} · {}",
                    reply.0.count_ones(),
                    cards(theirs),
                    b.name()
                ),
                result.into(),
            ];
            row.deal = Some(Deal {
                piles: vec![
                    Pile::new("you", ours, a.name()),
                    Pile::new("them", theirs, b.name()),
                ],
                result: result.into(),
            });
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn hand(cards: &str) -> [Card; 5] {
        cards
            .split_whitespace()
            .map(|s| s.parse::<Card>().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }

    #[test]
    fn wheel_royal_and_no_wraparound() {
        let rank = |s| evaluate(hand(s));
        let wheel = rank("AS 5S 3S 4S 2S");
        assert_eq!(wheel, Value(StraightFlush, [5, 4, 3, 2, 1]));
        assert!(wheel < rank("2H 3H 4H 5H 6H"));
        assert!(wheel > rank("AC AS AH AD KS"));
        assert_eq!(rank("AS KS 2H 3C 4S").0, HighCard);
        assert_eq!(rank("AH KH QH JH TH").name(), "Royal flush");
        assert!(rank("AD 2S 3C 4C 5H") < rank("6H 5D 4C 3S 2H"));
    }

    #[test]
    fn compare_each_kind_of_kicker_and_ignore_suits() {
        for (lower, higher) in [
            ("AS KH QD JS 7S", "AD KC QH JC 8H"),
            ("TH TD AC KH 2C", "TS TC AD KD 3S"),
            ("TC TD 4S 4H AD", "TH TS 5D 5C 2S"),
            ("7S 7D 6C 6H 2S", "7C 7H 6D 6S 3D"),
            ("3S 3D 3C AC QH", "3H 3C 3S AS KD"),
            ("8H 8D 8S AC AS", "9S 9C 9D 2S 2H"),
            ("6H 6D 6S 3C 3S", "6H 6D 6S 4C 4S"),
            ("TH TD TC TS KS", "TH TD TC TS AS"),
            ("AD KD 9D 8D 3D", "AH KH 9H 8H 4H"),
        ] {
            assert!(
                evaluate(hand(lower)) < evaluate(hand(higher)),
                "{lower} / {higher}"
            );
        }
        assert_eq!(
            evaluate(hand("AS JS 9S 7S 4S")),
            evaluate(hand("4H 9H AH 7H JH"))
        );
    }

    #[test]
    fn all_legal_choices_and_hand_only_reply() {
        let game = Draw {
            hand: hand("AS AH 2D 3C 4H"),
        };
        let mut counts = [0; 4];
        let mut keys = HashSet::new();
        for (plan, key, _) in game.plans() {
            counts[plan.0.count_ones() as usize] += 1;
            assert!(keys.insert(key));
        }
        assert_eq!(counts, [1, 5, 10, 10]);
        assert!(keys.contains("discard 2D 3C 4H"));
        for (cards, mask) in [
            ("AS AH AD 3C 4H", 0b11000),
            ("2S 2H 3D 4C 5H", 0b11100),
            ("2H 3H 4H 8H KD", 0b10000),
            ("AD 2S 3D 4C 5H", 0),
            ("7S 2H 3C 4D 5S", 0b00001),
            ("AS KS QC JD 2S", 0b11100),
        ] {
            assert_eq!(opponent(hand(cards)), Discard(mask));
        }
    }

    #[test]
    fn replacements_are_sequential_and_a_tie_scores_half() {
        let game = Draw {
            hand: hand("AS AH 2D 3C 4H"),
        };
        let mut unseen = hand("QC QD KH KD 7H").to_vec();
        unseen.extend(hand("AC 5S 9D QS 6D"));
        let lost = game.play(&Discard(0b11100), &unseen, true);
        assert_eq!(lost.score, 0.);
        assert!(lost.trace[0].contains("Three of a kind"));
        assert!(lost.trace[1].contains("Full house"));
        let deal = lost.deal.unwrap();
        assert_eq!(deal.piles[0].cards.join(" "), "AS AH AC 5S 9D");
        assert_eq!(deal.piles[1].note, "Full house");
        unseen.swap(8, 9);
        let won = game.play(&Discard(0b11100), &unseen, false);
        assert_eq!(won.score, 1.);
        assert!(won.trace.is_empty());
        let tie = Draw {
            hand: hand("AS KD QH JC TC"),
        };
        assert_eq!(
            tie.play(&Discard(0), &hand("AH KS QC JD TH"), false).score,
            0.5
        );
    }

    #[test]
    fn all_five_card_frequencies_and_distinct_values() {
        // https://en.wikipedia.org/wiki/Poker_probability#Frequency_of_5-card_poker_hands
        let card = |i: u8| Card {
            rank: i % 13 + 1,
            suit: i / 13,
        };
        let mut counts = [0; 9];
        let mut values = HashSet::new();
        for a in 0..52 {
            for b in 0..a {
                for c in 0..b {
                    for d in 0..c {
                        for e in 0..d {
                            let v = evaluate([a, b, c, d, e].map(card));
                            counts[v.0 as usize] += 1;
                            values.insert(v);
                        }
                    }
                }
            }
        }
        assert_eq!(
            counts,
            [
                1_302_540, 1_098_240, 123_552, 54_912, 10_200, 5_108, 3_744, 624, 40
            ]
        );
        assert_eq!(values.len(), 7_462);
    }
}
