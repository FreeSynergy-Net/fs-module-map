//! The limits of tile work.
//!
//! Pattern: Value object – read from the active profile, never above the ceilings.

mod defaults;

use std::num::NonZeroUsize;
use std::sync::LazyLock;

use fs_core_code::Coded;

use fs_object_tile::Zoom;

use crate::{ByteSize, TileCode};

/// No tile is larger than one page of the rpc side (`MAX_PAGE_BYTES` of `fs-rpc`, a fact of the protocol).
const TILE_BYTES_CEILING: u64 = 32 * 1024 * 1024;

/// The limits as a profile writes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileLimitValues {
    /// Largest tile, in bytes.
    pub tile_bytes: u64,
    /// Largest archive directory, decompressed, in bytes.
    pub directory_bytes: u64,
    /// Bytes the directory cache of one archive may hold.
    pub directory_budget: u64,
    /// Reads at the same time per archive.
    pub in_flight: u8,
    /// Highest zoom level.
    pub max_zoom: u8,
}

/// Pattern: Value object – the limits in force. The default is the shipped data (`catalog/settings.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileLimits {
    values: TileLimitValues,
}

impl TileLimits {
    /// The limits of a profile.
    ///
    /// # Errors
    /// `policy`: a value past its ceiling; the parameter `limit` names it.
    pub fn within_ceilings(values: TileLimitValues) -> Result<Self, Coded<TileCode>> {
        let mib = 1024 * 1024;
        let ceilings = [
            ("tile-bytes", values.tile_bytes, TILE_BYTES_CEILING),
            ("directory-bytes", values.directory_bytes, 4 * mib),
            ("directory-budget", values.directory_budget, 256 * mib),
            ("in-flight", u64::from(values.in_flight), 16),
        ];
        let past = ceilings
            .iter()
            .find(|(_, value, ceiling)| !(1..=*ceiling).contains(value))
            .map(|(name, ..)| *name)
            // The highest zoom of PMTiles v3; zoom 0 alone is a valid limit.
            .or_else(|| (values.max_zoom > 31).then_some("max-zoom"));
        match past {
            Some(name) => Err(Coded::new(TileCode::Policy).with_text("limit", name)),
            None => Ok(Self { values }),
        }
    }

    /// Largest tile.
    #[must_use]
    pub fn tile_bytes(&self) -> ByteSize {
        ByteSize::new(self.values.tile_bytes)
    }

    /// Largest directory, decompressed.
    #[must_use]
    pub fn directory_bytes(&self) -> ByteSize {
        ByteSize::new(self.values.directory_bytes)
    }

    /// What the directory cache of one archive may hold.
    #[must_use]
    pub fn directory_budget(&self) -> ByteSize {
        ByteSize::new(self.values.directory_budget)
    }

    /// Reads at the same time per archive.
    #[must_use]
    pub fn in_flight(&self) -> NonZeroUsize {
        NonZeroUsize::new(usize::from(self.values.in_flight)).unwrap_or(NonZeroUsize::MIN)
    }

    /// The zoom `level`, checked against the highest zoom in force (the ceiling of the standard is checked by `Zoom` itself).
    ///
    /// # Errors
    /// `invalid-zoom`: above the limit in force.
    pub fn zoom(&self, level: u8) -> Result<Zoom, Coded<TileCode>> {
        if level > self.values.max_zoom {
            return Err(Coded::new(TileCode::InvalidZoom));
        }
        Zoom::new(level).map_err(|_| Coded::new(TileCode::InvalidZoom))
    }

    /// Highest zoom level.
    #[must_use]
    pub fn max_zoom(&self) -> Zoom {
        Zoom::new(self.values.max_zoom)
            .unwrap_or_else(|_| unreachable!("checked below the ceiling 31"))
    }
}

impl Default for TileLimits {
    /// # Panics
    /// Never in a built crate: the shipped file is part of it and a test reads it.
    fn default() -> Self {
        static SHIPPED: LazyLock<TileLimits> = LazyLock::new(|| {
            defaults::shipped()
                .and_then(|values| TileLimits::within_ceilings(values).ok())
                .expect("the shipped catalog/settings.toml holds the tile limits")
        });
        *SHIPPED
    }
}
