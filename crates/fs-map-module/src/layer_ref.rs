//! A layer as it sits in a map.
//!
//! Pattern: Value Object - the id, the layer object and whether it is shown; the order is the position in the map.

use crate::{Layer, LayerId};

/// Whether a layer is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    /// Drawn.
    Shown,
    /// Kept, not drawn.
    Hidden,
}

/// Pattern: Value Object - one entry of the ordered layers of a map.
#[derive(Debug)]
pub struct LayerRef {
    id: LayerId,
    layer: Box<dyn Layer>,
    visibility: Visibility,
}

impl LayerRef {
    /// A shown layer with its id.
    #[must_use]
    pub fn new(id: LayerId, layer: Box<dyn Layer>) -> Self {
        Self {
            id,
            layer,
            visibility: Visibility::Shown,
        }
    }

    /// The same layer shown or hidden (a layer read back from a store keeps what it was).
    #[must_use]
    pub const fn with_visibility(mut self, visibility: Visibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// The id, unique in its map.
    #[must_use]
    pub const fn id(&self) -> LayerId {
        self.id
    }

    /// The layer object.
    #[must_use]
    pub fn layer(&self) -> &dyn Layer {
        self.layer.as_ref()
    }

    /// Drawn or not.
    #[must_use]
    pub const fn visibility(&self) -> Visibility {
        self.visibility
    }
}
