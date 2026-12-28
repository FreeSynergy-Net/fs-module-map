//! The tile natives of the maps module: the values of tile work (names, sizes, counts, the limits in force) and the codes that say why
//! tile work is not done. The tile address and the pure tile math are the object `fs-object-tile`; the point and the box are
//! `fs-object-place`. The source choice, the source catalogue with its terms, fetching and the cache follow in this crate.
//!
//! Pattern: Value objects over the core codes (`fs-core-code`), limits read from the shipped settings declaration.

#![deny(missing_docs)]

mod code;
mod limits;
mod name;
mod size;
mod source_name;

pub use code::TileCode;
pub use limits::{TileLimitValues, TileLimits};
pub use name::RegionName;
pub use size::{ByteSize, TileCount};
pub use source_name::SourceName;
