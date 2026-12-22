//! Six-card cribbage discard values using [Pagat's scoring rules](https://www.pagat.com/adders/crib6.html).
//! Count the show and heels, excluding pegging and the other player's kept hand.
use super::{Card, Deal, Game, Pile, ResultRow};

pub(super) struct Cribbage {
    pub hand: [Card; 6],
    pub own: bool,
}

pub(super) struct Discard {
    keep: [Card; 4],
    toss: [Card; 2],
}

/// Count a four-card hand or crib with its shared starter.
fn show(cards: [Card; 4], starter: Card, crib: bool) -> u8 {
    let mut points = 0;
    let mut ranks = [0u8; 14];
    let mut sums = [0u8; 16];
    sums[0] = 1;
    for card in cards.into_iter().chain([starter]) {
        let count = &mut ranks[usize::from(card.rank)];
        points += 2 * *count; // One new pair with each earlier card of this rank.
        *count += 1;
        // Descending totals count each physical card at most once per subset.
        let pip = usize::from(card.rank.min(10));
        for total in (pip..=15).rev() {
            sums[total] += sums[total - pip];
        }
    }
    points += 2 * sums[15];

    // Score each maximal consecutive block once per choice of repeated ranks.
    let (mut length, mut copies) = (0, 1);
    for count in ranks.into_iter().chain([0]) {
        if count == 0 {
            if length >= 3 {
                points += length * copies;
            }
            (length, copies) = (0, 1);
        } else {
            length += 1;
            copies *= count;
        }
    }
    if cards.iter().all(|c| c.suit == cards[0].suit) {
        if starter.suit == cards[0].suit {
            points += 5;
        } else if !crib {
            points += 4;
        }
    }
    let nobs = cards.iter().any(|c| c.rank == 11 && c.suit == starter.suit);
    points + u8::from(nobs)
}

impl Game for Cribbage {
    type Plan = Discard;

    fn plans(&self) -> Vec<(Discard, String, String)> {
        let mut plans = Vec::with_capacity(15);
        for i in 0..5 {
            for j in i + 1..6 {
                let [a, b] = [self.hand[i], self.hand[j]];
                let mut rest = self.hand.into_iter().filter(|&c| c != a && c != b);
                let plan = Discard {
                    keep: std::array::from_fn(|_| rest.next().unwrap()),
                    toss: [a, b],
                };
                plans.push((plan, format!("discard {a} {b}"), format!("Discard {a} {b}")));
            }
        }
        plans
    }

    fn play(&self, plan: &Discard, unseen: &[Card], trace: bool) -> ResultRow {
        // Uniform random opponent discards, followed by a distinct starter.
        let [x, y, starter] = [unseen[0], unseen[1], unseen[2]];
        let [a, b] = plan.toss;
        let sign = if self.own { 1 } else { -1 };
        let hand = i16::from(show(plan.keep, starter, false));
        let crib = sign * i16::from(show([a, b, x, y], starter, true));
        let heels = sign * 2 * i16::from(starter.rank == 11);
        let score = hand + crib + heels;
        let mut row = ResultRow {
            hand: hand.into(),
            crib: crib.into(),
            heels: heels.into(),
            score: score.into(),
            ..ResultRow::default()
        };
        if trace {
            let [p, q, r, s] = plan.keep;
            row.trace = vec![
                format!("Keep {p} {q} {r} {s}. The crib gets {a} {b} and {x} {y}."),
                format!(
                    "Starter {starter}. Hand {hand}, crib {crib:+}, heels {heels:+}, net {score:+}."
                ),
            ];
            row.deal = Some(Deal {
                piles: vec![
                    Pile::new("you", plan.keep, format!("{hand:+}")),
                    Pile::new(
                        "starter",
                        [starter],
                        if heels == 0 {
                            String::new()
                        } else {
                            format!("{heels:+}")
                        },
                    ),
                    Pile::new("crib", [a, b, x, y], format!("{crib:+}")),
                ],
                result: format!("{score:+} points"),
            });
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn cards<const N: usize>(text: &str) -> [Card; N] {
        let mut parts = text.split_whitespace();
        std::array::from_fn(|_| parts.next().unwrap().parse().unwrap())
    }

    #[test]
    fn fifteens_pairs_nobs_and_maximal_runs() {
        for (text, expected) in [
            ("5C 5D 5S JH 5H", 29),
            ("5C 5D 5S 5H JH", 28),
            ("6S 7H 7D 8C 2C", 16),
            ("9D TH TS JC QS", 10),
            ("9D TH TS TC JD", 15),
            ("9D 9S TH TC JD", 16),
            ("AS 2H 3D 4C 5D", 7),
            ("QS KD AH 3D 8H", 0),
        ] {
            let [a, b, c, d, cut] = cards(text);
            assert_eq!(show([a, b, c, d], cut, false), expected, "{text}");
        }
    }

    #[test]
    fn crib_flush_needs_the_starter() {
        let four = cards("2C 4C 8C KC");
        let [club, other] = cards("TC TS");
        assert_eq!(show(four, other, false), 4);
        assert_eq!(show(four, other, true), 0);
        for crib in [false, true] {
            assert_eq!(show(four, club, crib), 5);
            assert_eq!(show(cards("2C 4C 8C KS"), club, crib), 0);
        }
    }

    #[test]
    fn every_pair_in_hand_order_and_signed_dealer_points() {
        let mut game = Cribbage {
            hand: cards("2C 5S 4C 8C 5D KC"),
            own: true,
        };
        let plans = game.plans();
        let keys: BTreeSet<_> = plans.iter().map(|p| &p.1).collect();
        assert_eq!((plans.len(), keys.len()), (15, 15));
        let (choice, _, label) = plans.iter().find(|p| p.1 == "discard 5S 5D").unwrap();
        assert_eq!(label, "Discard 5S 5D");
        assert_eq!(choice.keep, cards("2C 4C 8C KC"));
        let unseen = cards::<3>("5C 5H JH");
        let ours = game.play(choice, &unseen, true);
        assert_eq!(
            (ours.hand, ours.crib, ours.heels, ours.score),
            (4., 28., 2., 34.)
        );
        assert!(!ours.trace.is_empty());
        let deal = ours.deal.unwrap();
        assert_eq!(deal.piles[2].cards, ["5S", "5D", "5C", "5H"]);
        assert_eq!(deal.result, "+34 points");
        game.own = false;
        let theirs = game.play(choice, &unseen, false);
        assert_eq!(
            (theirs.hand, theirs.crib, theirs.heels, theirs.score),
            (4., -28., -2., -26.)
        );
        assert!(theirs.trace.is_empty());
    }
}
