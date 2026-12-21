//! Local, immutable opening evidence. The default reader has no external dependencies.
//!
//! ```
//! use senchess_openings::PositionKey;
//! let key = PositionKey::from_epd("r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq -")?;
//! #[cfg(feature = "catalog")]
//! assert!(key.openings().any(|l| l.eco() == "C60"));
//! # Ok::<(), senchess_openings::InvalidKey>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod key;
pub use key::{InvalidKey, PositionKey};
#[cfg(feature = "rules")]
mod rules;
#[cfg(feature = "rules")]
pub use rules::{Board, Error};

/// Version of the three bundled data sets. Source revisions are recorded in DATA.md.
pub const CATALOG_VERSION: &str = "0.1.0";
#[cfg(feature = "catalog")]
pub mod catalog;
#[cfg(any(feature = "catalog", feature = "theory", feature = "statistics"))]
mod index;
#[cfg(feature = "statistics")]
pub mod statistics;
#[cfg(feature = "theory")]
pub mod theory;
