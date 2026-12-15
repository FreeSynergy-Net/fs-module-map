//! Where a map opens.
//!
//! Pattern: Value Object - the centre and the zoom, both as objects.

use fs_kernel_types::GeoPoint;
use fs_tiles::Zoom;

/// Pattern: Value Object - the starting view of a map: the centre (`GeoPoint` of fs-kernel-types, the one coordinate type)
/// and the zoom (`fs_tiles::Zoom`, checked against the limits by the library that owns them, not a bare number).
#[derive(Clone, Copy, Debug)]
pub struct StartView {
    centre: GeoPoint,
    zoom: Zoom,
}

impl StartView {
    /// The view at `centre` and `zoom`.
    #[must_use]
    pub const fn new(centre: GeoPoint, zoom: Zoom) -> Self {
        Self { centre, zoom }
    }

    /// The centre.
    #[must_use]
    pub const fn centre(&self) -> GeoPoint {
        self.centre
    }

    /// The zoom.
    #[must_use]
    pub const fn zoom(&self) -> Zoom {
        self.zoom
    }
}
