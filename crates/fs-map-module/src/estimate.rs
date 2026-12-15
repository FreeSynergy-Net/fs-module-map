//! What an offline region would cost in tiles.
//!
//! Pattern: Value Object - the count the plan of a region gives; nothing was asked of any source.

use fs_tiles::{TileCount, Zoom};

/// Pattern: Value Object - the number of tiles of a planned region, in total and per zoom. The size in bytes is NOT here: it
/// would need the source, so it comes back from the host with the progress.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estimate {
    tiles: TileCount,
    per_zoom: Vec<(Zoom, TileCount)>,
}

impl Estimate {
    /// An estimate of `tiles` in total, as `per_zoom`.
    #[must_use]
    pub const fn new(tiles: TileCount, per_zoom: Vec<(Zoom, TileCount)>) -> Self {
        Self { tiles, per_zoom }
    }

    /// The tiles in total.
    #[must_use]
    pub const fn tiles(&self) -> TileCount {
        self.tiles
    }

    /// The tiles of each zoom of the range.
    #[must_use]
    pub fn per_zoom(&self) -> &[(Zoom, TileCount)] {
        &self.per_zoom
    }
}
