/// The four supplied fields do not encode a standard position key.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidKey;

impl std::fmt::Display for InvalidKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("expected placement, turn, KQkq rights and legal en passant target")
    }
}
impl std::error::Error for InvalidKey {}

/// Exact position identifier shared by all three indexes. See DATA.md for the byte layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct PositionKey(pub(crate) [u8; 34]);

impl PositionKey {
    /// Use an already packed key verbatim. Unmatched bytes yield empty lookups.
    pub const fn from_bytes(bytes: [u8; 34]) -> Self {
        Self(bytes)
    }

    /// Borrow the packed key without allocating.
    pub const fn as_bytes(&self) -> &[u8; 34] {
        &self.0
    }

    /// Pack exactly four canonical EPD fields, without operations or move counters.
    /// This checks syntax only. The caller must ensure a legal position and supply
    /// `-` unless an en passant capture is legal, including king safety.
    /// Use `Board::from_fen` with the `rules` feature for a full FEN.
    pub fn from_epd(epd: &str) -> Result<Self, InvalidKey> {
        let mut fields = epd.split_ascii_whitespace();
        let key = Self::pack(&mut fields)?;
        if fields.next().is_some() {
            return Err(InvalidKey);
        }
        Ok(key)
    }

    pub(super) fn pack(
        fields: &mut std::str::SplitAsciiWhitespace<'_>,
    ) -> Result<Self, InvalidKey> {
        let mut next = || fields.next().ok_or(InvalidKey);
        let mut key = [0; 34];
        let mut ranks = next()?.split('/');
        // EPD starts on a8. The low nibble of the first byte represents a1.
        for rank in (0..8).rev() {
            let mut file = 0;
            let mut gap = false;
            for ch in ranks.next().ok_or(InvalidKey)?.bytes() {
                if file >= 8 {
                    return Err(InvalidKey);
                }
                if (b'1'..=b'8').contains(&ch) && !gap {
                    file += usize::from(ch - b'0');
                    gap = true;
                } else {
                    let piece = b"PNBRQKpnbrqk"
                        .iter()
                        .position(|&p| p == ch)
                        .ok_or(InvalidKey)?
                        + 1;
                    let sq = rank * 8 + file;
                    key[sq / 2] |= (piece as u8) << (4 * (sq % 2));
                    file += 1;
                    gap = false;
                }
            }
            if file != 8 {
                return Err(InvalidKey);
            }
        }
        if ranks.next().is_some() {
            return Err(InvalidKey);
        }
        let ep_rank = match next()? {
            "w" => b'6',
            "b" => {
                key[32] = 16;
                b'3'
            }
            _ => return Err(InvalidKey),
        };
        let rights = next()?;
        if rights != "-" {
            let mut chars = rights.bytes().peekable();
            for (bit, ch) in b"KQkq".iter().enumerate() {
                if chars.next_if_eq(ch).is_some() {
                    key[32] |= 1 << bit;
                }
            }
            if chars.next().is_some() {
                return Err(InvalidKey);
            }
        }
        key[33] = match next()?.as_bytes() {
            b"-" => 0,
            &[file @ b'a'..=b'h', rank] if rank == ep_rank => (rank - b'1') * 8 + file - b'a' + 1,
            _ => return Err(InvalidKey),
        };
        Ok(Self(key))
    }
}
