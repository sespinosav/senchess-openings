//! Bounded offline analysis. Scores are estimates from the original mover's perspective.
use crate::{
    PositionKey,
    index::{rows, text, u32le},
};
static DIRECTORY: &[u8] = include_bytes!("../data/theory.idx");
static DATA: &[u8] = include_bytes!("../data/theory.bin");

/// A normalized root score. Positive values favor the side to move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Score {
    /// Stockfish centipawns.
    Centipawns(i16),
    /// Signed distance to mate in moves.
    Mate(i16),
}
/// The UCI score may be a bound, even when a principal variation is available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    /// No bound flag in the reported search.
    Estimate,
    /// Score is at least this value.
    Lower,
    /// Score is at most this value.
    Upper,
}
/// One MultiPV result with the first eight plies at most.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Variation {
    /// First move in lowercase UCI.
    pub uci: &'static str,
    /// Space-separated UCI principal variation, beginning with the root move.
    pub pv: &'static str,
    /// Root perspective.
    pub score: Score,
    /// Search bound, if reported.
    pub bound: Bound,
    /// Reported search depth in plies.
    pub depth: u8,
    /// Nodes reported by the engine for this result.
    pub nodes: u32,
}
impl PositionKey {
    /// Up to three lines in engine order. Absence means no published evaluation.
    pub fn theory(&self) -> impl ExactSizeIterator<Item = Variation> + use<> {
        rows(self.as_bytes(), DIRECTORY, DATA, 56).map(|r| {
            let v = i16::from_le_bytes([r[2], r[3]]);
            let pv = text(&r[8..]);
            Variation {
                score: if r[0] & 1 == 1 {
                    Score::Mate(v)
                } else {
                    Score::Centipawns(v)
                },
                bound: match r[0] >> 1 {
                    1 => Bound::Lower,
                    2 => Bound::Upper,
                    _ => Bound::Estimate,
                },
                depth: r[1],
                nodes: u32le(&r[4..]),
                uci: pv.split_ascii_whitespace().next().unwrap(),
                pv,
            }
        })
    }
}
