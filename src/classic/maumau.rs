//! Mau-Mau for two on a 32-card deck, played to the end against the search.
//!
//! Follow the suit or rank on the pile. A 7 makes the next player draw two
//! unless they pass it on with another 7. An 8 skips the other player, so its
//! owner moves again. A Jack goes on anything but a Jack and names a suit.
//! The turned-up starter has no effect.
//!
//! A game is its seed and the list of moves. Replaying both gives the position,
//! so the caller holds no engine state and any game can be reproduced.
use super::{Card, SUITS};
use crate::search::{Game as _, Line, Search, Settings};
use anyhow::{Context, Result, bail, ensure};
use rand::{RngCore, SeedableRng, rngs::StdRng, seq::SliceRandom};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{fmt, str::FromStr};

#[cfg(not(target_arch = "wasm32"))]
mod learn;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use learn::batch;

const SEATS: [&str; 2] = ["you", "crab"];
const YOU: usize = 0;
const CRAB: usize = 1;
const HAND: usize = 5;
/// Search per move. In self-play 6000 beat 1500 in only 51.5% of games.
const TRIALS: usize = 4000;
const SEVEN: u8 = 0;
const EIGHT: u8 = 1;
const JACK: u8 = 4;
const SEVENS: u32 = 0x0101_0101;
const JACKS: u32 = SEVENS << JACK;

const fn suit(card: u8) -> u8 {
    card / 8
}
const fn rank(card: u8) -> u8 {
    card % 8
}
const fn of_suit(suit: u8) -> u32 {
    0xff << (8 * suit)
}
/// Card numbers in a set, lowest first.
fn each(mut set: u32) -> impl Iterator<Item = u8> {
    std::iter::from_fn(move || {
        let card = set.trailing_zeros();
        set &= set.checked_sub(1)?;
        Some(card as u8)
    })
}
fn set(cards: impl IntoIterator<Item = u8>) -> u32 {
    cards.into_iter().fold(0, |set, n| set | 1 << n)
}
/// Cards are numbered by suit, then 7 8 9 T J Q K A.
fn card(n: u8) -> Card {
    Card {
        rank: if rank(n) == 7 { 1 } else { rank(n) + 7 },
        suit: suit(n),
    }
}
fn number(card: Card) -> Result<u8> {
    let rank = match card.rank {
        1 => 7,
        7.. => card.rank - 7,
        _ => bail!("{card} is not in a 32-card deck"),
    };
    Ok(card.suit * 8 + rank)
}
fn name(suit: u8) -> char {
    SUITS[usize::from(suit)] as char
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Move {
    /// The suit to follow next. Only a Jack can change it.
    Play(u8, u8),
    Draw,
    /// Keep a playable card that was just drawn.
    Pass,
}
impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Play(n, wish) if rank(n) == JACK => write!(f, "{}:{}", card(n), name(wish)),
            Self::Play(n, _) => write!(f, "{}", card(n)),
            Self::Draw => f.write_str("draw"),
            Self::Pass => f.write_str("pass"),
        }
    }
}
impl FromStr for Move {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        Ok(match s {
            "draw" => Self::Draw,
            "pass" => Self::Pass,
            _ => {
                let (code, wish) = s.split_once(':').unzip();
                let n = number(code.unwrap_or(s).parse()?)?;
                let wish = match wish {
                    Some(w) => SUITS
                        .iter()
                        .position(|&s| w.as_bytes() == [s])
                        .context("Name a suit from CDHS")? as u8,
                    None => suit(n),
                };
                Self::Play(n, wish)
            }
        })
    }
}

#[derive(Clone)]
struct Table {
    hands: [u32; 2],
    /// Drawn from the end.
    stock: Vec<u8>,
    /// Played cards under the top one. They become the stock when it runs out.
    pile: u32,
    top: u8,
    suit: u8,
    /// Cards to draw for unanswered sevens.
    owed: u8,
    /// Set while the mover decides whether to play the card just drawn.
    drawn: Option<u8>,
    turn: usize,
    shuffles: u64,
    /// Moves made, which bounds a playout.
    clock: u32,
}

impl Table {
    fn deal(rng: &mut StdRng, first: usize) -> Self {
        let mut stock: Vec<u8> = (0..32).collect();
        stock.shuffle(rng);
        let hands = [(); 2].map(|()| set(stock.split_off(stock.len() - HAND)));
        let top = stock.pop().expect("The deck outlasts two hands");
        Self {
            hands,
            stock,
            pile: 0,
            top,
            suit: suit(top),
            owed: 0,
            drawn: None,
            turn: first,
            shuffles: rng.next_u64(),
            clock: 0,
        }
    }
    /// The cards the rules accept on the pile right now.
    fn fits(&self) -> u32 {
        if self.owed > 0 {
            SEVENS
        } else if rank(self.top) == JACK {
            of_suit(self.suit) & !JACKS
        } else {
            of_suit(self.suit) | SEVENS << rank(self.top) | JACKS
        }
    }
    fn playable(&self) -> u32 {
        let hand = self.drawn.map_or(self.hands[self.turn], |n| 1 << n);
        hand & self.fits()
    }
    fn over(&self) -> bool {
        self.hands.contains(&0)
    }
    fn draw(&mut self) -> Option<u8> {
        if self.stock.is_empty() {
            self.stock.extend(each(self.pile));
            self.pile = 0;
            self.stock
                .shuffle(&mut StdRng::seed_from_u64(self.shuffles));
            self.shuffles = self.shuffles.wrapping_add(1);
        }
        let n = self.stock.pop()?;
        self.hands[self.turn] |= 1 << n;
        Some(n)
    }
    fn end_turn(&mut self) {
        self.drawn = None;
        self.turn = 1 - self.turn;
    }
}

impl crate::search::Game for Table {
    type Action = Move;
    fn actor(&self) -> Option<usize> {
        (!self.over()).then_some(self.turn)
    }
    fn actions(&self, out: &mut Vec<Move>) {
        // A winning Jack has nothing left to wish for.
        let last = self.hands[self.turn].is_power_of_two();
        for n in each(self.playable()) {
            if rank(n) == JACK && !last {
                out.extend((0..4).map(|wish| Move::Play(n, wish)));
            } else {
                out.push(Move::Play(n, suit(n)));
            }
        }
        out.push(if self.drawn.is_some() {
            Move::Pass
        } else {
            Move::Draw
        });
    }
    fn apply(&mut self, choice: Move) {
        self.clock += 1;
        match choice {
            Move::Play(n, wish) => {
                self.hands[self.turn] &= !(1 << n);
                self.pile |= 1 << self.top;
                self.top = n;
                self.suit = wish;
                if rank(n) == SEVEN {
                    self.owed += 2;
                }
                if rank(n) == EIGHT {
                    self.drawn = None;
                } else {
                    self.end_turn();
                }
            }
            // Paying for sevens leaves the turn open.
            Move::Draw if self.owed > 0 => {
                for _ in 0..std::mem::take(&mut self.owed) {
                    self.draw();
                }
            }
            Move::Draw => {
                self.drawn = self.draw();
                if self.drawn.is_none() || self.playable() == 0 {
                    self.end_turn();
                }
            }
            Move::Pass => self.end_turn(),
        }
    }
    fn key(&self, choice: Move) -> u64 {
        match choice {
            Move::Play(n, wish) => u64::from(n) << 2 | u64::from(wish),
            Move::Draw => 128,
            Move::Pass => 129,
        }
    }
    /// Any unseen card is equally likely to be anywhere. Reading the other
    /// player's draws as well was worth half a percent in self-play.
    fn redeal(&mut self, seat: usize, rng: &mut StdRng) {
        let foe = 1 - seat;
        let unseen = !(self.hands[seat] | self.pile | 1 << self.top);
        self.stock.clear();
        self.stock.extend(each(unseen));
        self.stock.shuffle(rng);
        let held = self.hands[foe].count_ones() as usize;
        self.hands[foe] = set(self.stock.split_off(self.stock.len() - held));
        self.shuffles = rng.next_u64();
    }
    /// Shed the longest suit, use sevens and eights early and keep Jacks back.
    /// Twice these weights won only 47.8% of games against them.
    fn instinct(&self, choices: &[Move], out: &mut Vec<f32>) {
        let hand = self.hands[self.turn];
        let count = |s| (hand & of_suit(s)).count_ones() as f32 / 2.;
        out.extend(choices.iter().map(|&choice| match choice {
            Move::Play(n, wish) if rank(n) == JACK => count(wish) - 2.5,
            Move::Play(n, _) if rank(n) <= EIGHT => count(suit(n)) + 1.,
            Move::Play(n, _) => count(suit(n)),
            Move::Draw | Move::Pass => -4.,
        }));
    }
    fn clock(&self) -> u32 {
        self.clock
    }
    fn scores(&self, out: &mut Vec<f32>) {
        out.extend(match self.hands {
            [0, _] => [1., 0.],
            [_, 0] => [0., 1.],
            _ => [0.5, 0.5],
        });
    }
}

/// Rounds are short, so every playout can reach the end.
fn settings() -> Settings {
    Settings {
        explore: 1.2,
        horizon: 400,
        ..Settings::default()
    }
}

/// The dealt table and what happened at it.
struct Game {
    table: Table,
    log: Vec<Value>,
}

impl Game {
    fn new(seed: u64, first: usize) -> Self {
        Self {
            table: Table::deal(&mut StdRng::seed_from_u64(seed), first),
            log: vec![],
        }
    }
    fn play(&mut self, choice: Move) -> Result<()> {
        let mut legal = vec![];
        ensure!(!self.table.over(), "The game is over");
        self.table.actions(&mut legal);
        ensure!(legal.contains(&choice), "{choice} is not a legal move here");
        let who = self.table.turn;
        let held = self.table.hands[who];
        self.table.apply(choice);
        let drawn = self.table.hands[who] & !held;
        self.log.push(json!({
            "by": SEATS[who],
            "move": choice.to_string(),
            "drew": drawn.count_ones(),
            "cards": if who == YOU { cards(drawn) } else { vec![] },
        }));
        Ok(())
    }
    fn think(&self, iterations: usize, seed: u64) -> Vec<Line<Move>> {
        let mut search = Search::new(self.table.clone(), self.table.turn, seed, settings());
        search.run(iterations);
        search.lines()
    }
    /// Give every legal move the same effort, best first. A move the search
    /// would dismiss early still gets a fair estimate.
    fn rank(&self, iterations: usize, seed: u64) -> Vec<Line<Move>> {
        let (table, mut moves) = (&self.table, vec![]);
        table.actions(&mut moves);
        let mut lines: Vec<_> = moves
            .into_iter()
            .filter_map(|choice| {
                let mut search =
                    Search::committed(table.clone(), table.turn, seed, settings(), choice);
                search.run(iterations);
                search
                    .lines()
                    .into_iter()
                    .find(|line| line.action == choice)
            })
            .collect();
        lines.sort_by(|a, b| b.value.total_cmp(&a.value));
        lines
    }
}

fn cards(set: u32) -> Vec<String> {
    each(set).map(|n| card(n).to_string()).collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    #[serde(rename = "game")]
    _game: String,
    seed: Option<u64>,
    first: Option<String>,
    #[serde(default)]
    moves: Vec<String>,
    /// Search iterations for the crab's reply.
    trials: Option<usize>,
    /// Search iterations for each of your legal moves, to compare them.
    rank: Option<usize>,
    #[serde(default)]
    trace: bool,
}

/// One compared move, with an approximate 95% margin. The search adapts as it
/// learns, which spread repeated runs about 15% wider than coin flips would.
fn row(line: &Line<Move>) -> Value {
    let spread = (line.value * (1. - line.value) / f64::from(line.visits)).sqrt();
    json!({
        "move": line.action.to_string(),
        "value": line.value,
        "margin": 1.96 * 1.15 * spread,
        "visits": line.visits,
    })
}

/// Replay a game and, on the crab's turn, choose its move. The report holds
/// what you can see. Only `trace` adds the crab's own estimates. With `rank`,
/// your turn comes with every legal move compared, from what you can see alone.
pub fn run(input: Value) -> Result<Value> {
    let q: Request = serde_json::from_value(input)?;
    let seed = q.seed.unwrap_or(1967);
    let trials = q.trials.unwrap_or(TRIALS);
    for n in [trials, q.rank.unwrap_or(1)] {
        ensure!((1..=100_000).contains(&n), "Use 1 to 100000 trials");
    }
    let first = match q.first.as_deref() {
        None | Some("you") => YOU,
        Some("crab") => CRAB,
        Some(_) => bail!("Choose you or crab to go first"),
    };
    let mut game = Game::new(seed, first);
    let start = card(game.table.top).to_string();
    for (i, text) in q.moves.iter().enumerate() {
        text.parse()
            .and_then(|choice| game.play(choice))
            .with_context(|| format!("Move {} ({text})", i + 1))?;
    }
    let table = &game.table;
    let turn = table.actor();
    let mut legal = vec![];
    if turn == Some(YOU) {
        table.actions(&mut legal);
    }
    let mut report = json!({
        "mode": "maumau",
        "seed": seed,
        "first": SEATS[first],
        "start": start,
        "hand": cards(table.hands[YOU]),
        "crab": table.hands[CRAB].count_ones(),
        "top": card(table.top).to_string(),
        "suit": name(table.suit).to_string(),
        "owed": table.owed,
        "stock": table.stock.len(),
        "turn": turn.map(|p| SEATS[p]),
        "legal": legal.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "log": game.log,
    });
    // Keep the search away from the stream that dealt the real cards.
    let salt = (q.moves.len() as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    match (turn, q.rank) {
        (None, _) => {
            report["winner"] = json!(SEATS[usize::from(table.hands[CRAB] == 0)]);
            report["left"] = json!(cards(table.hands[CRAB]));
        }
        (Some(CRAB), _) => {
            let lines = game.think(trials, seed ^ salt);
            report["reply"] = json!(lines[0].action.to_string());
            if q.trace {
                report["rows"] = lines.iter().filter(|l| l.visits > 0).map(row).collect();
            }
        }
        (_, Some(iterations)) => {
            let lines = game.rank(iterations, seed ^ salt);
            report["rows"] = lines.iter().map(row).collect();
        }
        _ => {}
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::Rng;

    fn hand(codes: &str) -> u32 {
        set(codes
            .split_whitespace()
            .map(|c| number(c.parse().unwrap()).unwrap()))
    }
    /// Your move, with every unlisted card in the stock.
    fn table(top: &str, you: &str, crab: &str) -> Table {
        let top = hand(top).trailing_zeros() as u8;
        let hands = [hand(you), hand(crab)];
        Table {
            hands,
            stock: each(!(hands[0] | hands[1] | 1 << top)).collect(),
            pile: 0,
            top,
            suit: suit(top),
            owed: 0,
            drawn: None,
            turn: YOU,
            shuffles: 5,
            clock: 0,
        }
    }
    fn legal(t: &Table) -> String {
        let mut out = vec![];
        t.actions(&mut out);
        out.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    }
    fn play(t: &mut Table, codes: &str) {
        for code in codes.split_whitespace() {
            assert!(
                legal(t).split(' ').any(|m| m == code),
                "{code} not in {}",
                legal(t)
            );
            t.apply(code.parse().unwrap());
        }
    }

    #[test]
    fn follow_suit_or_rank() {
        let t = table("9H", "9S KH AC JD", "7C 8C");
        assert_eq!(legal(&t), "JD:C JD:D JD:H JD:S KH 9S draw");
        assert_eq!(legal(&table("9H", "TS AC", "7C 8C")), "draw");
    }
    #[test]
    fn jacks_name_a_suit_and_never_cover_a_jack() {
        let mut t = table("9H", "JD KH", "JC TS 9C");
        play(&mut t, "JD:S");
        assert_eq!(legal(&t), "TS draw");
        // A Jack turned up at the start counts as its own suit.
        assert_eq!(legal(&table("JH", "JS KH 9C", "7C")), "KH draw");
    }
    #[test]
    fn sevens_add_up_until_someone_pays() {
        let mut t = table("9H", "7H KS", "7S JC AC");
        play(&mut t, "7H");
        assert_eq!(legal(&t), "7S draw");
        play(&mut t, "7S");
        assert_eq!((t.owed, legal(&t).as_str()), (4, "draw"));
        play(&mut t, "draw");
        // Paying does not cost the turn.
        assert_eq!((t.owed, t.turn, t.hands[YOU].count_ones()), (0, YOU, 5));
        assert!(legal(&t).contains("KS"));
    }
    #[test]
    fn eights_keep_the_turn_and_a_last_card_always_wins() {
        let mut t = table("9H", "8H 7H", "7S AC");
        play(&mut t, "8H 7H");
        assert_eq!((t.actor(), t.hands[YOU]), (None, 0));
        let mut t = table("9H", "JD", "7S AC");
        assert_eq!(legal(&t), "JD:D draw");
        play(&mut t, "JD:D");
        assert_eq!(t.actor(), None);
    }
    #[test]
    fn a_drawn_card_can_be_played_or_kept() {
        let mut t = table("9H", "TS AC", "7C 8C");
        t.stock = vec![
            number("KC".parse().unwrap()).unwrap(),
            number("KH".parse().unwrap()).unwrap(),
        ];
        play(&mut t, "draw");
        assert_eq!((t.turn, legal(&t).as_str()), (YOU, "KH pass"));
        play(&mut t, "pass draw");
        // The crab's king of clubs does not fit, so the turn comes back.
        assert_eq!((t.turn, t.hands[CRAB]), (YOU, hand("7C 8C KC")));
    }
    #[test]
    fn the_pile_is_shuffled_back_and_an_empty_table_passes() {
        let mut t = table("9H", "TS AC", "7C 8C");
        (t.pile, t.stock) = (hand("KS"), vec![]);
        play(&mut t, "draw");
        assert_eq!((t.hands[YOU], t.pile, t.turn), (hand("TS AC KS"), 0, CRAB));
        play(&mut t, "draw");
        assert_eq!((t.hands[CRAB], t.turn), (hand("7C 8C"), YOU));
    }

    fn chance(t: &Table, rng: &mut StdRng) -> Move {
        let mut moves = vec![];
        t.actions(&mut moves);
        moves[rng.random_range(0..moves.len())]
    }
    #[test]
    fn every_card_stays_in_the_game() {
        for seed in 0..300 {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut t = Table::deal(&mut rng, YOU);
            while t.actor().is_some() {
                t.apply(chance(&t, &mut rng));
                let stock = set(t.stock.iter().copied());
                let places = [t.hands[0], t.hands[1], stock, t.pile, 1 << t.top];
                assert_eq!(places.iter().fold(0, |all, p| all | p), u32::MAX);
                assert_eq!(places.iter().map(|p| p.count_ones()).sum::<u32>(), 32);
            }
        }
    }
    #[test]
    fn the_crab_cannot_react_to_cards_it_should_not_see() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut game = Game::new(12, CRAB);
        game.play("draw".parse().unwrap()).unwrap();
        game.table.turn = CRAB;
        let think = |game: &Game| {
            let lines = game.think(300, 5);
            lines
                .iter()
                .map(|l| (l.action.to_string(), l.visits, l.value))
                .collect::<Vec<_>>()
        };
        let before = (game.table.hands[YOU], think(&game));
        game.table.redeal(CRAB, &mut rng);
        assert_ne!(before.0, game.table.hands[YOU]);
        assert_eq!(before.1, think(&game));
    }
    #[test]
    fn ranking_covers_every_move_and_ignores_the_crabs_hand() {
        let mut game = Game::new(12, YOU);
        let rank = |game: &Game| {
            let rows = game.rank(200, 5);
            let rows = rows.iter().map(|l| (l.action.to_string(), l.value));
            rows.collect::<Vec<_>>()
        };
        let mut legal = vec![];
        game.table.actions(&mut legal);
        let (crab, before) = (game.table.hands[CRAB], rank(&game));
        assert_eq!(before.len(), legal.len());
        assert!(before.is_sorted_by(|a, b| a.1 >= b.1));
        game.table.redeal(YOU, &mut StdRng::seed_from_u64(3));
        assert_ne!(crab, game.table.hands[CRAB]);
        assert_eq!(before, rank(&game));
        // A card that ends the round is certain to win.
        game.table = table("9H", "KH", "7C 8C");
        assert_eq!(rank(&game)[0], ("KH".to_owned(), 1.));
    }
    #[test]
    fn reports_replay_and_reveal_only_your_cards() -> Result<()> {
        let mut moves: Vec<String> = vec![];
        let ask = |moves: &[String]| {
            run(json!({"game":"maumau","seed":8,"first":"crab","moves":moves,"trials":60}))
        };
        let last = loop {
            let report = ask(&moves)?;
            assert_eq!(report, ask(&moves)?);
            let next = match report["turn"].as_str() {
                Some("crab") => report["reply"].clone(),
                Some(_) => report["legal"][0].clone(),
                None => break report,
            };
            assert!(report.get("left").is_none() && report.get("rows").is_none());
            moves.push(next.as_str().unwrap().to_owned());
        };
        let left = last["left"].as_array().unwrap().len();
        assert_eq!(last["winner"] == "crab", left == 0);
        for event in last["log"].as_array().unwrap() {
            assert!(event["by"] == "you" || event["cards"] == json!([]));
        }
        for bad in [
            json!({"moves":["6H"]}),
            json!({"moves":["AS:Z"]}),
            json!({"first":"dealer"}),
        ] {
            let mut q = json!({"game":"maumau"});
            q.as_object_mut()
                .unwrap()
                .extend(bad.as_object().unwrap().clone());
            assert!(run(q).is_err());
        }
        Ok(())
    }

    #[derive(Clone, Copy)]
    enum Player {
        Random,
        Instinct,
        Search(usize),
    }
    fn duel(seed: u64, players: [Player; 2]) -> f64 {
        let mut game = Game::new(seed, (seed % 2) as usize);
        let mut rng = StdRng::seed_from_u64(!seed);
        while let Some(who) = game.table.actor() {
            let choice = match players[who] {
                Player::Random => chance(&game.table, &mut rng),
                Player::Instinct => {
                    let (mut moves, mut odds) = (vec![], vec![]);
                    game.table.actions(&mut moves);
                    game.table.instinct(&moves, &mut odds);
                    let best = (0..moves.len()).max_by(|&a, &b| odds[a].total_cmp(&odds[b]));
                    moves[best.unwrap()]
                }
                Player::Search(n) => game.think(n, rng.next_u64())[0].action,
            };
            game.play(choice).unwrap();
        }
        f64::from(u8::from(game.table.hands[0] == 0))
    }
    /// How often the first player wins when both get each seat on every deal.
    fn rate(deals: u64, a: Player, b: Player) -> f64 {
        use rayon::prelude::*;
        let wins: f64 = (0..deals)
            .into_par_iter()
            .map(|seed| duel(seed, [a, b]) + 1. - duel(seed, [b, a]))
            .sum();
        wins / (2 * deals) as f64
    }
    #[test]
    fn the_crab_beats_a_player_without_a_plan() {
        assert!(rate(60, Player::Search(100), Player::Random) > 0.85);
    }
    /// `cargo test --release strength -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement for release builds"]
    fn strength() {
        let crab = Player::Search(TRIALS);
        println!("random   {:.3}", rate(300, crab, Player::Random));
        println!("instinct {:.3}", rate(1500, crab, Player::Instinct));
    }
}
