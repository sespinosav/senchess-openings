//! Historical frequencies from rated games. Each observation is one played ply.
use crate::{
    PositionKey,
    index::{rows, text, u32le},
};

static DIRECTORY: &[u8] = include_bytes!("../data/statistics.idx");
static DATA: &[u8] = include_bytes!("../data/statistics.bin");

/// Lichess speed as reported by the game event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speed {
    /// Bullet, excluding ultra-bullet.
    Bullet,
    /// Blitz.
    Blitz,
    /// Rapid.
    Rapid,
    /// Classical.
    Classical,
}
/// Mover rating cohort. Bounds are inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band(u8);
impl Band {
    /// Below 1200, six 200-point intervals, then 2400 and above.
    pub fn for_rating(rating: u16) -> Self {
        Self((rating.saturating_sub(1000) / 200).min(7) as u8)
    }
    /// Range in the unsigned 16-bit rating domain.
    pub fn range(self) -> std::ops::RangeInclusive<u16> {
        let base = 1000 + 200 * u16::from(self.0);
        let low = if self.0 == 0 { 0 } else { base };
        let high = if self.0 == 7 { u16::MAX } else { base + 199 };
        low..=high
    }
}
/// One move, speed and rating cohort. Results always use White's perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    /// Played move.
    pub uci: &'static str,
    /// Mover's rating band.
    pub band: Band,
    /// Time class.
    pub speed: Speed,
    /// White wins.
    pub white: u32,
    /// Drawn games.
    pub draws: u32,
    /// Black wins.
    pub black: u32,
}
impl Observation {
    /// Number of recorded move occurrences, including repeated positions.
    pub fn games(self) -> u64 {
        u64::from(self.white) + u64::from(self.draws) + u64::from(self.black)
    }
}
impl PositionKey {
    /// All nonempty move/segment cells. No row indicates missing evidence.
    pub fn statistics(&self) -> impl ExactSizeIterator<Item = Observation> + use<> {
        rows(self.as_bytes(), DIRECTORY, DATA, 20).map(|r| Observation {
            uci: text(&r[..5]),
            speed: [Speed::Bullet, Speed::Blitz, Speed::Rapid, Speed::Classical][r[5] as usize],
            band: Band(r[6]),
            white: u32le(&r[8..]),
            draws: u32le(&r[12..]),
            black: u32le(&r[16..]),
        })
    }
    /// Empirical move distribution for a specific cohort with raw sample counts.
    pub fn frequencies(
        &self,
        speed: Speed,
        rating: u16,
    ) -> impl Iterator<Item = (Observation, f64)> + use<> {
        let band = Band::for_rating(rating);
        let cells = move |r: &Observation| r.speed == speed && r.band == band;
        let n: u64 = self
            .statistics()
            .filter(cells)
            .map(Observation::games)
            .sum();
        self.statistics()
            .filter(cells)
            .map(move |r| (r, r.games() as f64 / n as f64))
    }
}
