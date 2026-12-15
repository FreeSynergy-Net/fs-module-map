//! What an import may read.
//!
//! Pattern: Parameter Object (data with a floor) - the values are handed in as data by the caller; the three caps are also
//! floors in code: a wider value is clamped to the floor, so a profile can be stricter, never wider.

/// The most bytes of a file, floor in code.
const BYTES_FLOOR: usize = 1 << 20;
/// The most layers (features) of a file, floor in code.
const LAYERS_FLOOR: usize = 500;
/// The deepest nesting of a file, floor in code.
const DEPTH_FLOOR: usize = 16;

/// Pattern: Parameter Object - the size, layer count and depth limits of one import.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwsLimits {
    bytes: usize,
    layers: usize,
    depth: usize,
}

impl OwsLimits {
    /// The shipped defaults: the floors themselves.
    #[must_use]
    pub const fn standard() -> Self {
        Self::new(BYTES_FLOOR, LAYERS_FLOOR, DEPTH_FLOOR)
    }

    /// Limits from a profile; each value wider than its floor is clamped to the floor.
    #[must_use]
    pub const fn new(bytes: usize, layers: usize, depth: usize) -> Self {
        Self {
            bytes: if bytes > BYTES_FLOOR {
                BYTES_FLOOR
            } else {
                bytes
            },
            layers: if layers > LAYERS_FLOOR {
                LAYERS_FLOOR
            } else {
                layers
            },
            depth: if depth > DEPTH_FLOOR {
                DEPTH_FLOOR
            } else {
                depth
            },
        }
    }

    /// The most bytes.
    #[must_use]
    pub const fn bytes(&self) -> usize {
        self.bytes
    }

    /// The most layers.
    #[must_use]
    pub const fn layers(&self) -> usize {
        self.layers
    }

    /// The deepest nesting.
    #[must_use]
    pub const fn depth(&self) -> usize {
        self.depth
    }
}
