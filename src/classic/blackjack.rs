//! Single-deck hit and stand decisions. The dealer's hole card is reserved
//! before the player acts, with no peek. Each result scores the outcome only.

use super::{Card, Deal, Game, Pile, ResultRow};

pub(super) struct Blackjack {
    pub hand: Vec<Card>,
    pub up: Card,
    pub hit_soft: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Plan {
    Stand,
    HitOnce,
    Hit17,
    Hit19,
}

impl Plan {
    fn hit(self, value: u8, first: bool) -> bool {
        value < 21
            && match self {
                Self::Stand => false,
                Self::HitOnce => first,
                Self::Hit17 => first || value < 17,
                Self::Hit19 => first || value < 19,
            }
    }
}

// Count every ace as one. At most one ace can be promoted without busting.
#[derive(Default)]
struct Points {
    hard: u8,
    ace: bool,
}

impl Points {
    fn new(cards: &[Card]) -> Self {
        let mut points = Self::default();
        for &c in cards {
            points.add(c);
        }
        points
    }

    fn add(&mut self, card: Card) {
        self.hard += card.rank.min(10);
        self.ace |= card.rank == 1;
    }

    fn soft(&self) -> bool {
        self.ace && self.hard <= 11
    }

    fn value(&self) -> u8 {
        self.hard + if self.soft() { 10 } else { 0 }
    }
}

impl std::fmt::Display for Points {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.soft() {
            f.write_str("soft ")?;
        }
        write!(f, "{}", self.value())
    }
}

pub(super) fn total(hand: &[Card]) -> u8 {
    Points::new(hand).value()
}

impl Game for Blackjack {
    type Plan = Plan;

    fn plans(&self) -> Vec<(Plan, String, String)> {
        let mut choices = vec![(Plan::Stand, "stand".into(), "Stand".into())];
        if total(&self.hand) < 21 {
            choices.extend([
                (Plan::HitOnce, "hit".into(), "Hit once and stand".into()),
                (Plan::Hit17, "hit17".into(), "Hit, then draw to 17".into()),
                (Plan::Hit19, "hit19".into(), "Hit, then draw to 19".into()),
            ]);
        }
        choices
    }

    fn play(&self, plan: &Plan, unseen: &[Card], trace: bool) -> ResultRow {
        let mut row = ResultRow::default();
        let mut deck = unseen.iter().copied();
        let hole = deck.next().unwrap();
        let mut player = Points::new(&self.hand);
        let mut ours = self.hand.clone();
        let natural = self.hand.len() == 2 && player.value() == 21;
        if trace {
            row.trace.push(format!(
                "You start on {player}. The dealer shows {}.",
                self.up
            ));
        }
        let mut first = true;
        while plan.hit(player.value(), first) {
            let card = deck.next().unwrap();
            player.add(card);
            first = false;
            if trace {
                ours.push(card);
                row.trace.push(format!("You draw {card} for {player}."));
            }
        }
        if player.value() > 21 {
            if trace {
                row.trace.push("You bust. The dealer does not draw.".into());
                row.deal = Some(Deal {
                    piles: vec![
                        Pile::new("you", ours, &player),
                        Pile::new("them", [self.up], ""),
                    ],
                    result: "You bust.".into(),
                });
            }
            return row;
        }
        let mut dealer = Points::new(&[self.up, hole]);
        let mut theirs = vec![self.up, hole];
        let dealer_natural = dealer.value() == 21;
        if trace {
            row.trace.push(if natural {
                "You have a natural.".into()
            } else {
                format!("You stand on {player}.")
            });
            row.trace
                .push(format!("The dealer reveals {hole} for {dealer}."));
        }
        while !natural
            && (dealer.value() < 17 || (self.hit_soft && dealer.value() == 17 && dealer.soft()))
        {
            let card = deck.next().unwrap();
            dealer.add(card);
            if trace {
                theirs.push(card);
                row.trace
                    .push(format!("The dealer draws {card} for {dealer}."));
            }
        }
        let (score, message) = match (natural, dealer_natural) {
            (true, true) => (0.5, "Two naturals tie."),
            (true, false) => (1., "Your natural wins."),
            (false, true) => (0., "The dealer's natural wins."),
            _ if dealer.value() > 21 => (1., "The dealer busts. You win."),
            _ if player.value() > dealer.value() => (1., "Your total wins."),
            _ if player.value() == dealer.value() => (0.5, "Equal totals tie."),
            _ => (0., "The dealer's total wins."),
        };
        row.score = score;
        if trace {
            row.trace.push(message.into());
            row.deal = Some(Deal {
                piles: vec![
                    Pile::new("you", ours, &player),
                    Pile::new("them", theirs, &dealer),
                ],
                result: message.into(),
            });
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Plan::*;

    fn cards(s: &str) -> Vec<Card> {
        s.split_whitespace().map(|x| x.parse().unwrap()).collect()
    }
    fn game(hand: &str, up: &str) -> Blackjack {
        Blackjack {
            hand: cards(hand),
            up: up.parse().unwrap(),
            hit_soft: false,
        }
    }

    #[test]
    fn aces_revalue_with_each_draw() {
        let mut hand = Points::new(&cards("AC AS AH"));
        assert!(hand.soft());
        assert_eq!(hand.value(), 13);
        hand.add("8C".parse().unwrap());
        assert_eq!(hand.value(), 21);
        hand.add("AD".parse().unwrap());
        assert_eq!(hand.value(), 12);
        assert!(!hand.soft());
        assert_eq!(total(&cards("KS QC JD")), 30);
    }

    #[test]
    fn natural_beats_drawn_twenty_one_and_pushes_another_natural() {
        let natural = game("AH KD", "AS");
        let drawn = game("AH 5H 5S", "AS");
        for g in [&natural, &drawn] {
            assert_eq!(g.plans().len(), 1);
            assert_eq!(g.plans()[0].0, Stand);
        }
        assert_eq!(natural.play(&Stand, &cards("QC"), false).score, 0.5);
        assert_eq!(natural.play(&Stand, &cards("2C"), false).score, 1.);
        assert_eq!(drawn.play(&Stand, &cards("QC"), false).score, 0.);
        assert_eq!(drawn.play(&Stand, &cards("2C 8D"), false).score, 0.5);
    }

    #[test]
    fn hole_is_reserved_but_not_checked_before_player_actions() {
        let g = game("8C 3D", "AH");
        let row = g.play(&HitOnce, &cards("KH TS"), true);
        assert_eq!(row.score, 0.);
        assert!(row.trace[1].contains("TS"));
        assert!(row.trace[3].contains("KH"));
        let deal = row.deal.unwrap();
        assert_eq!(deal.piles[0].cards, ["8C", "3D", "TS"]);
        assert_eq!(deal.piles[1].cards, ["AH", "KH"]);
    }

    #[test]
    fn dealer_hits_soft_seventeen_only_when_enabled() {
        let mut g = game("JC 8H", "AS");
        assert_eq!(g.play(&Stand, &cards("6D 2D"), false).score, 1.);
        g.hit_soft = true;
        assert_eq!(g.play(&Stand, &cards("6D 2D"), false).score, 0.);
        assert_eq!(g.play(&Stand, &cards("6D TC"), false).score, 1.);
    }

    #[test]
    fn hits_are_mandatory_then_stop_at_the_selected_threshold() {
        let g = game("5D 4H", "7H");
        let choices = g.plans();
        assert_eq!(choices.len(), 4);
        for ((plan, _, _), expected) in choices.iter().zip([0., 0., 0.5, 1.]) {
            let row = g.play(plan, &cards("TH 5C 3S 4D"), false);
            assert_eq!(row.score, expected);
            assert!(row.trace.is_empty());
        }
        let nineteen = game("9D TS", "8H");
        for plan in [HitOnce, Hit17, Hit19] {
            assert_eq!(nineteen.play(&plan, &cards("TH 5C"), false).score, 0.);
        }
    }

    #[test]
    fn a_player_bust_ends_the_round_before_a_possible_dealer_bust() {
        let g = game("9C 3H", "TD");
        let unseen = cards("6S KH");
        assert_eq!(g.play(&Stand, &unseen, false).score, 1.);
        let row = g.play(&HitOnce, &unseen, true);
        assert_eq!(row.score, 0.);
        assert!(row.trace.last().unwrap().contains("You bust"));
        assert!(row.trace.iter().all(|line| !line.contains("6S")));
        assert_eq!(row.deal.unwrap().piles[1].cards, ["TD"]);
    }
}
