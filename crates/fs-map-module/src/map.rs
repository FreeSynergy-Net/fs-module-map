//! A saved map.
//!
//! Pattern: Aggregate - a map owns its ordered layers and keeps them valid (Composite once layer groups come); it asks each
//! layer to check itself and answers yes, no, or what is missing.

use crate::{Layer, LayerId, LayerRef, MapName, SharingProfile, StartView, StyleName, Verdict};

/// Pattern: Aggregate - what a person decided about looking at a map: the name, the starting view, the layers in drawing
/// order (first = bottom), the style BY NAME and the sharing profile (who may see it).
#[derive(Debug)]
pub struct Map {
    name: MapName,
    start: StartView,
    layers: Vec<LayerRef>,
    style: StyleName,
    sharing: SharingProfile,
}

impl Map {
    /// A map without layers. The sharing profile is always said by the caller (the service reads it from the settings);
    /// there is no default here.
    #[must_use]
    pub const fn new(
        name: MapName,
        start: StartView,
        style: StyleName,
        sharing: SharingProfile,
    ) -> Self {
        Self {
            name,
            start,
            layers: Vec::new(),
            style,
            sharing,
        }
    }

    /// The name.
    #[must_use]
    pub const fn name(&self) -> &MapName {
        &self.name
    }

    /// The starting view.
    #[must_use]
    pub const fn start(&self) -> StartView {
        self.start
    }

    /// The name of the style in the style catalog.
    #[must_use]
    pub const fn style(&self) -> &StyleName {
        &self.style
    }

    /// The rights profile that says who may see the map.
    #[must_use]
    pub const fn sharing(&self) -> &SharingProfile {
        &self.sharing
    }

    /// The layers in drawing order.
    #[must_use]
    pub fn layers(&self) -> &[LayerRef] {
        &self.layers
    }

    /// Puts `layer` on top under `id` when the layer says it may be here ([`Layer::check`]) and the id is free.
    pub fn add_layer(&mut self, _id: LayerId, _layer: Box<dyn Layer>) -> Verdict {
        todo!("MP-1b: free id, then layer.check(self), then push")
    }

    /// Takes the layer `id` out.
    pub fn remove_layer(&mut self, _id: LayerId) -> Verdict {
        todo!("MP-1b: no-such-layer when absent")
    }

    /// Moves the layer `id` to `position` (0 = bottom).
    pub fn move_layer(&mut self, _id: LayerId, _position: usize) -> Verdict {
        todo!("MP-1b: no-such-layer or bad-position")
    }
}
