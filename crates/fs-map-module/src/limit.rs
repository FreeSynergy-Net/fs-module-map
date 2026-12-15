//! How many layers a map may hold.
//!
//! Pattern: Value Object - a limit that says what it limits. The default is DATA this crate ships; the service reads the
//! settings profile of the seat in MP-1c and hands that value in instead.

/// The default cap of layers in one map (a default, never a floor: a profile may lower or raise it).
const DEFAULT_LAYERS: usize = 10_000;

/// Pattern: Value Object - the most layers one map may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerLimit(usize);

impl LayerLimit {
    /// The shipped default.
    #[must_use]
    pub const fn standard() -> Self {
        Self(DEFAULT_LAYERS)
    }

    /// A limit of `layers` (from a settings profile).
    #[must_use]
    pub const fn new(layers: usize) -> Self {
        Self(layers)
    }

    /// Whether a map that holds `held` layers may take one more.
    #[must_use]
    pub const fn allows_one_more(self, held: usize) -> bool {
        held < self.0
    }
}

/// The default cap of one stored map record, in bytes (a default as data; the service passes the profile's value).
const DEFAULT_RECORD_BYTES: usize = 1 << 20;

/// Pattern: Value Object - the most bytes one stored map record may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordLimit(usize);

impl RecordLimit {
    /// The shipped default: 1 MiB.
    #[must_use]
    pub const fn standard() -> Self {
        Self(DEFAULT_RECORD_BYTES)
    }

    /// A limit of `bytes` (from a settings profile).
    #[must_use]
    pub const fn new(bytes: usize) -> Self {
        Self(bytes)
    }

    /// Whether a record of `bytes` fits.
    #[must_use]
    pub const fn allows(self, bytes: usize) -> bool {
        bytes <= self.0
    }
}

/// Pattern: Parameter Object (data with a default) - what a person may set about the size of a map: the layers and the record.
/// The default ships as data; a settings profile replaces it, and nothing picks its own limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapLimits {
    /// The most layers of one map.
    pub layers: LayerLimit,
    /// The biggest stored record of one map.
    pub record: RecordLimit,
}

impl MapLimits {
    /// The shipped defaults.
    #[must_use]
    pub const fn standard() -> Self {
        Self {
            layers: LayerLimit::standard(),
            record: RecordLimit::standard(),
        }
    }
}

/// Pattern: Value Object - the most offline regions one person may keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionLimit(usize);

impl RegionLimit {
    /// A limit of `regions` (from a settings profile).
    #[must_use]
    pub const fn new(regions: usize) -> Self {
        Self(regions)
    }

    /// Whether a person who holds `held` regions may keep one more.
    #[must_use]
    pub const fn allows_one_more(self, held: usize) -> bool {
        held < self.0
    }
}

/// The default cap of regions of one person (a default as data).
const DEFAULT_REGIONS: usize = 100;
/// The default cap of tiles of one region (the figure of the cut; the host's `RegionDownload` has the last word).
const DEFAULT_REGION_TILES: u64 = 200_000;

/// Pattern: Parameter Object (data with a default) - what a person may set about offline regions: how many, how big (in tiles)
/// and how big a stored record. Nothing picks its own limits: the composition root hands them in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionLimits {
    /// The most regions of one person.
    pub regions: RegionLimit,
    /// The most tiles of one region (a floor of sanity; terms and the real count rule are the host's).
    pub tiles: fs_tiles::TileCount,
    /// The biggest stored record of one region.
    pub record: RecordLimit,
}

impl RegionLimits {
    /// The shipped defaults.
    #[must_use]
    pub const fn standard() -> Self {
        Self {
            regions: RegionLimit::new(DEFAULT_REGIONS),
            tiles: fs_tiles::TileCount::new(DEFAULT_REGION_TILES),
            record: RecordLimit::new(1 << 16),
        }
    }
}
