//! Counted things.
//!
//! Pattern: Value object – a number that says what it counts. `ByteSize` belongs into `fs-kernel-types` (card).

/// Pattern: Value object – a size in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ByteSize(u64);

impl ByteSize {
    /// A size of `bytes`.
    #[must_use]
    pub const fn new(bytes: u64) -> Self {
        Self(bytes)
    }

    /// The number of bytes.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.0
    }
}

/// Pattern: Value object – a number of tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileCount(pub(crate) u64);

impl TileCount {
    /// A number of `tiles`.
    #[must_use]
    pub const fn new(tiles: u64) -> Self {
        Self(tiles)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}
