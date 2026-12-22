//! Mau-Mau as numbers. See `crate::learn`.
use super::*;
use crate::learn::{Batch, Games, Guide, Learn, Options, Row};

/// A move with any card but a Jack, one for each Jack and wish, draw and pass.
const MOVES: usize = 28 + 16 + 2;

impl Learn for Table {
    type Rules = ();
    const SEATS: usize = 2;
    /// Two players who never play what they could would go on forever.
    const LIMIT: u32 = 1000;

    fn settings() -> Settings {
        settings()
    }
    fn guide((): &()) -> Guide {
        let mut actions = vec![String::new(); MOVES];
        let plays = (0..32).flat_map(|n| (0..4).map(move |wish| Move::Play(n, wish)));
        for choice in plays.chain([Move::Draw, Move::Pass]) {
            actions[number(choice)] = choice.to_string();
        }
        Guide {
            // Sets of cards are in the order 7 8 9 T J Q K A, first all clubs,
            // then diamonds, hearts and spades.
            numbers: vec![
                ("my_hand", 32),
                ("top", 32),
                // The suit to follow, which a Jack may have changed.
                ("suit", 4),
                // Played cards under the top one, until they are shuffled back.
                ("pile", 32),
                // The card just drawn, while its owner may still play it.
                ("drawn", 32),
                // Whether anyone is making that choice.
                ("choosing", 1),
                ("my_turn", 1),
                // In eighths, as is the size of the other hand.
                ("owed", 1),
                ("their_hand", 1),
                // In 32nds.
                ("stock", 1),
            ],
            cards: vec![],
            actions,
            names: vec![],
            traits: vec![],
            features: vec![],
        }
    }
    fn deal((): &(), seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let first = (rng.next_u32() >> 31) as usize;
        Self::deal(&mut rng, first)
    }
    fn number(&self, choice: Move) -> usize {
        number(choice)
    }
    fn observe(&self, seat: usize, out: &mut Row<f32>, _: &mut Row<i32>) {
        let mine = self.turn == seat;
        let mut cards = |set: u32| out.put_all((0..32).map(|n| (set >> n & 1) as f32));
        cards(self.hands[seat]);
        cards(1 << self.top);
        out.put_all((0..4).map(|s| f32::from(u8::from(s == self.suit))));
        let mut cards = |set: u32| out.put_all((0..32).map(|n| (set >> n & 1) as f32));
        cards(self.pile);
        cards(self.drawn.filter(|_| mine).map_or(0, |n| 1 << n));
        out.flag(self.drawn.is_some());
        out.flag(mine);
        out.put(f32::from(self.owed) / 8.);
        out.put(self.hands[1 - seat].count_ones() as f32 / 8.);
        out.put(self.stock.len() as f32 / 32.);
    }
}

fn number(choice: Move) -> usize {
    match choice {
        Move::Play(n, wish) if rank(n) == JACK => 28 + usize::from(suit(n) * 4 + wish),
        // Close the gap that the Jacks leave in each suit.
        Move::Play(n, _) => usize::from(n - suit(n) - u8::from(rank(n) > JACK)),
        Move::Draw => MOVES - 2,
        Move::Pass => MOVES - 1,
    }
}

pub(crate) fn batch(options: &Options) -> Result<Box<dyn Games>> {
    Ok(Box::new(Batch::<Table>::new((), options)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learn::checks;

    #[test]
    fn numbers_are_complete_and_leak_nothing() {
        checks::sound::<Table>(&(), 200);
    }
    #[test]
    fn batches_run() {
        checks::runs::<Table>(|| ());
    }
    #[test]
    fn actions_are_named_and_numbered_alike() {
        let names = <Table as Learn>::guide(&()).actions;
        assert_eq!(names.len(), MOVES);
        for (i, name) in names.iter().enumerate() {
            assert_eq!(number(name.parse().unwrap()), i, "{name}");
        }
    }
    /// `cargo test --release lengths -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement for release builds"]
    fn lengths() {
        let mut all = vec![];
        for seed in 0..20_000 {
            let mut t = <Table as Learn>::deal(&(), seed);
            let mut rng = StdRng::seed_from_u64(seed);
            while !t.over() {
                let mut moves = vec![];
                t.actions(&mut moves);
                t.apply(moves[rng.next_u32() as usize % moves.len()]);
            }
            all.push(t.clock);
        }
        all.sort_unstable();
        println!(
            "median {} 99% {} max {}",
            all[10_000], all[19_800], all[19_999]
        );
    }
}
