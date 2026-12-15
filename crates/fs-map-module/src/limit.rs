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
