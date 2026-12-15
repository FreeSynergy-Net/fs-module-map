//! What a person may set about the module: the size of a page, the size of a map, and the defaults of a new map.
//!
//! Pattern: Parameter Object (data with a default) - the default ships as data here and a settings profile replaces it; no number or
//! name stands in the code of a command. Nothing picks its own profile: the composition root hands the limits in.

use fs_interfaces::object::ProfileRef;
use fs_map_module::{MapLimits, RegionLimits, StyleName};
use fs_tiles::TileLimits;

/// How many maps a page holds: when the caller names none, and the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize {
    default: u32,
    max: u32,
}

impl PageSize {
    /// A page of `default` maps when none is asked, never more than `max` (and never fewer than one).
    #[must_use]
    pub const fn new(default: u32, max: u32) -> Self {
        let max = if max == 0 { 1 } else { max };
        let default = if default == 0 || default > max {
            max
        } else {
            default
        };
        Self { default, max }
    }

    /// The default size: 100, at most 500 (the limit the command `map.list` declares).
    #[must_use]
    pub const fn standard() -> Self {
        Self::new(100, 500)
    }

    /// How many to give for a caller who asked `asked` (0 = nothing named).
    #[must_use]
    pub fn of(self, asked: u32) -> usize {
        (if asked == 0 {
            self.default
        } else {
            asked.min(self.max)
        }) as usize
    }
}

/// The limits and defaults of the module.
#[derive(Clone, Debug)]
pub struct Limits {
    /// The page size.
    pub page: PageSize,
    /// The most layers of a map and the biggest record, told to every map and to the store.
    pub maps: MapLimits,
    /// How many regions a person keeps, how big one may be (a floor of sanity) and how big its record.
    pub regions: RegionLimits,
    /// The zoom ceiling and the other limits of the tile library (the data default of that library).
    pub tiles: TileLimits,
    /// The style of a new map that names none.
    pub style: StyleName,
    /// The sharing profile of a new map that names none: who may see it. Data, never evaluated in this module.
    pub sharing: ProfileRef,
}

impl Limits {
    /// The shipped defaults: 100 maps a page, 10 000 layers and 1 MiB a map, the default style, and the owner only.
    /// (Card: the settings profile store replaces them when it is usable.)
    ///
    /// # Panics
    /// Never: the two names are valid.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            page: PageSize::standard(),
            maps: MapLimits::standard(),
            regions: RegionLimits::standard(),
            tiles: TileLimits::default(),
            style: StyleName::fixed("style.map.default"),
            sharing: ProfileRef::named("owner-only").expect("a valid profile name"),
        }
    }
}
