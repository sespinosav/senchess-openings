//! Named lines, exact move order, and all occurrences of a position.
use crate::{
    PositionKey,
    index::{rows, u16le, u32le},
};
static NAMES: &str = include_str!("../data/names.txt");
static LINES: &[u8] = include_bytes!("../data/lines.bin");
static ORDER: &[u8] = include_bytes!("../data/order.bin");
static DIRECTORY: &[u8] = include_bytes!("../data/catalog.idx");
static MATCHES: &[u8] = include_bytes!("../data/catalog.bin");

/// Number of named UCI routes.
pub const LINE_COUNT: usize = include_bytes!("../data/lines.bin").len() / 6;

/// A versioned route. Multiple routes can share a name or final position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Line(usize);
impl Line {
    fn field(self, n: usize) -> &'static str {
        let row = &LINES[self.0 * 6..];
        let start = u32le(row) as usize;
        NAMES[start..start + u16le(&row[4..])]
            .split('\t')
            .nth(n)
            .unwrap()
    }
    /// Stable route identifier derived from the ordered UCI moves.
    pub fn id(self) -> &'static str {
        self.field(0)
    }
    /// ECO classification, not a unique identifier.
    pub fn eco(self) -> &'static str {
        self.field(1)
    }
    /// Full English catalog name.
    pub fn name(self) -> &'static str {
        self.field(2)
    }
    /// All UCI moves, separated by single spaces.
    pub fn moves(self) -> &'static str {
        self.field(3)
    }
    /// Every compatible (zero-based ply offset, next move) on this route.
    pub fn continuations(self, b: &PositionKey) -> impl Iterator<Item = (usize, &'static str)> {
        b.routes().filter_map(move |r| {
            if r.line == self {
                Some((r.ply, r.next?))
            } else {
                None
            }
        })
    }
}
/// All routes ordered by ID.
pub fn lines() -> impl ExactSizeIterator<Item = Line> {
    (0..LINE_COUNT).map(Line)
}
/// Find a specific route by its exact, case-sensitive ID.
pub fn line(id: &str) -> Option<Line> {
    let mut lo = 0;
    let mut hi = LINE_COUNT;
    while lo < hi {
        let m = (lo + hi) / 2;
        match Line(m).id().cmp(id) {
            std::cmp::Ordering::Equal => return Some(Line(m)),
            std::cmp::Ordering::Less => lo = m + 1,
            std::cmp::Ordering::Greater => hi = m,
        }
    }
    None
}
fn ordered(i: usize) -> Line {
    Line(u16le(&ORDER[2 * i..]))
}
/// Exact UCI prefix, using complete moves separated by one space. Empty matches all.
pub fn prefix(path: &str) -> impl Iterator<Item = Line> + '_ {
    let mut lo = 0;
    let mut hi = LINE_COUNT;
    while lo < hi {
        let m = (lo + hi) / 2;
        if ordered(m).moves() < path {
            lo = m + 1
        } else {
            hi = m
        }
    }
    (lo..LINE_COUNT)
        .map(ordered)
        .take_while(move |l| l.moves().starts_with(path))
        .filter(move |l| {
            path.is_empty() || matches!(l.moves().as_bytes().get(path.len()), None | Some(b' '))
        })
}

/// An occurrence can be a transposition or the end of a route.
#[derive(Clone, Copy, Debug)]
pub struct Occurrence {
    /// Catalog route containing the position.
    pub line: Line,
    /// Number of half-moves already played in this route.
    pub ply: usize,
    /// Next UCI, absent at an endpoint.
    pub next: Option<&'static str>,
}
impl PositionKey {
    /// Every compatible occurrence across all move orders, including endpoints.
    pub fn routes(&self) -> impl Iterator<Item = Occurrence> + use<> {
        rows(self.as_bytes(), DIRECTORY, MATCHES, 3).map(|r| {
            let line = Line(u16le(r));
            let ply = r[2] as usize;
            Occurrence {
                line,
                ply,
                next: line.moves().split_ascii_whitespace().nth(ply),
            }
        })
    }
    /// Names ending at this exact position. Retains transposed aliases.
    pub fn openings(&self) -> impl Iterator<Item = Line> + use<> {
        self.routes().filter(|r| r.next.is_none()).map(|r| r.line)
    }
}
