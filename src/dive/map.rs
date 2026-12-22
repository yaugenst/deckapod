//! The rooms of one depth. Four paths wander down from the top without crossing
//! and all end at the guardian.
use super::*;

const TOP: usize = ROWS - 1;

impl Dive {
    /// The rooms you could go to next.
    pub fn open(&self) -> impl Iterator<Item = usize> + use<> {
        let row = usize::from(self.row);
        let ways = match row.checked_sub(1) {
            None => u8::MAX,
            Some(last) => self.ways[last][usize::from(self.col)],
        };
        let rooms = self.map.get(row).copied().unwrap_or_default();
        (0..COLS).filter(move |&c| ways & 1 << c != 0 && rooms[c] != Site::None)
    }

    pub(super) fn chart(&mut self) {
        self.rolls = 0;
        let mut dice = self.luck(purpose::MAP);
        let mut ways = [[0u8; COLS]; ROWS];
        let mut there = [[false; COLS]; ROWS];
        let mut starts = [0, 1, 2, 3];
        starts.shuffle(&mut dice);
        // Three different ways in, and a fourth path that shares one.
        for start in [
            starts[0],
            starts[1],
            starts[2],
            starts[dice.random_range(0..3)],
        ] {
            let mut at: usize = start;
            there[0][at] = true;
            for row in 0..TOP - 1 {
                let low = at.saturating_sub(1);
                let high = (at + 1).min(COLS - 1);
                let mut to = dice.random_range(low..=high);
                // Two paths may meet, but never cross.
                if to > at && ways[row][at + 1] & 1 << at != 0
                    || to < at && ways[row][at - 1] & 1 << at != 0
                {
                    to = at;
                }
                ways[row][at] |= 1 << to;
                there[row + 1][to] = true;
                at = to;
            }
            ways[TOP - 1][at] = 1;
        }
        self.map = Default::default();
        self.map[TOP][0] = Site::Guardian;
        for (row, there) in there.iter().enumerate().take(TOP) {
            for (col, there) in there.iter().enumerate() {
                if *there {
                    self.map[row][col] = self.furnish(row, col, &ways, &mut dice);
                }
            }
        }
        // Every depth has something to buy and something to be afraid of.
        for site in [Site::Trader, Site::Brute] {
            if self.map.iter().flatten().any(|&s| s == site) {
                continue;
            }
            let mut plain = List::<(u8, u8), 16>::default();
            for row in 2..TOP - 1 {
                for col in 0..COLS {
                    if matches!(self.map[row][col], Site::Fight | Site::Deal) {
                        plain.push((row as u8, col as u8));
                    }
                }
            }
            if !plain.is_empty() {
                let (row, col) = plain[dice.random_range(0..plain.len())];
                self.map[usize::from(row)][usize::from(col)] = site;
            }
        }
        self.ways = ways;
    }

    fn furnish(&self, row: usize, col: usize, ways: &[[u8; COLS]; ROWS], dice: &mut Dice) -> Site {
        let roll = dice.random_range(0..100);
        let site = match (row, roll) {
            (0, _) => Site::Fight,
            (_, _) if row == TOP - 1 => Site::Pocket,
            (1, 0..60) => Site::Fight,
            (1, _) => Site::Deal,
            (_, 0..38) => Site::Fight,
            (_, 38..58) => Site::Deal,
            (_, 58..76) => Site::Brute,
            (_, 76..90) => Site::Trader,
            _ => Site::Chest,
        };
        // Nothing special twice in a row on one path.
        let above = (0..COLS).filter(|&c| row > 0 && ways[row - 1][c] & 1 << col != 0);
        let same = above.map(|c| self.map[row - 1][c]).any(|s| s == site);
        if same && !matches!(site, Site::Fight | Site::Deal) {
            Site::Fight
        } else {
            site
        }
    }
}
