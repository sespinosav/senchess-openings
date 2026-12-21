use crate::PositionKey;
use senchess_rules_engine::Position;
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// Invalid input is distinct from a valid position outside the data.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The rules library rejected the six-field FEN.
    InvalidFen,
    /// The move is invalid or illegal on this board.
    IllegalMove,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidFen => "invalid standard FEN",
            Self::IllegalMove => "illegal UCI move",
        })
    }
}
impl std::error::Error for Error {}

/// A standard position with a cached, exact opening index key.
#[derive(Clone, Copy, Debug)]
pub struct Board {
    position: Position,
    key: PositionKey,
}
impl Default for Board {
    fn default() -> Self {
        Self::from_fen(START).unwrap()
    }
}
impl Board {
    /// Parse a six-field FEN. Move counters do not affect lookup.
    pub fn from_fen(fen: &str) -> Result<Self, Error> {
        Position::parse(fen).map(Self::new).ok_or(Error::InvalidFen)
    }
    /// Replay whitespace-separated UCI from the initial position.
    pub fn from_moves(moves: &str) -> Result<Self, Error> {
        let mut p = Position::parse(START).unwrap();
        for m in moves.split_ascii_whitespace() {
            p = p.play(m).ok_or(Error::IllegalMove)?;
        }
        Ok(Self::new(p))
    }
    /// Construct from the local Senchess Rules position.
    pub fn new(position: Position) -> Self {
        let fen = position.fen();
        let mut fields = fen.split_ascii_whitespace();
        let mut key = PositionKey::pack(&mut fields)
            .expect("Rules emits standard FEN")
            .0;
        if key[33] != 0 {
            let sq = key[33] - 1;
            let file = b'a' + sq % 8;
            let rank = b'1' + sq / 8;
            key[33] = 0;
            // Only a legal pawn capture counts. A pinned pawn may not capture.
            let from_rank = if position.black() { b'4' } else { b'5' };
            for from_file in [file - 1, file + 1] {
                if !(b'a'..=b'h').contains(&from_file) {
                    continue;
                }
                let from = usize::from((from_rank - b'1') * 8 + from_file - b'a');
                let piece = (key[from / 2] >> (4 * (from % 2))) & 15;
                let bytes = [from_file, from_rank, file, rank];
                if (piece == 1 || piece == 7)
                    && position
                        .play(std::str::from_utf8(&bytes).unwrap())
                        .is_some()
                {
                    key[33] = sq + 1;
                    break;
                }
            }
        }
        Self {
            position,
            key: PositionKey(key),
        }
    }
    /// Play one legal UCI move without mutating this board.
    pub fn play(&self, uci: &str) -> Result<Self, Error> {
        self.position
            .play(uci)
            .map(Self::new)
            .ok_or(Error::IllegalMove)
    }
    /// Exact packed placement, turn, castling rights and legal en passant.
    pub fn key(&self) -> [u8; 34] {
        self.key.0
    }
    /// Full six-field FEN for interchange.
    pub fn fen(&self) -> String {
        self.position.fen()
    }
}

impl std::ops::Deref for Board {
    type Target = PositionKey;
    fn deref(&self) -> &Self::Target {
        &self.key
    }
}
