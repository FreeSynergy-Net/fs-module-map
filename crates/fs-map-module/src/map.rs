//! A saved map.
//!
//! Pattern: Aggregate - a map owns its ordered layers and keeps them valid (Composite once layer groups come); it asks each
//! layer to check itself and answers yes, no, or what is missing.

use fs_interfaces::object::ProfileRef;

use fs_kernel_decision::Ruling;

use crate::{
    Layer, LayerId, LayerLimit, LayerRef, MapCode, MapName, Refusal, StartView, StyleName, Verdict,
};

/// Pattern: Aggregate - what a person decided about looking at a map: the name, the starting view, the layers in drawing
/// order (first = bottom), the style BY NAME and the sharing profile (who may see it).
#[derive(Debug)]
pub struct Map {
    name: MapName,
    start: StartView,
    layers: Vec<LayerRef>,
    style: StyleName,
    sharing: ProfileRef,
    limit: LayerLimit,
}

impl Map {
    /// A map without layers. The sharing profile is always said by the caller (the service reads it from the settings);
    /// there is no default here.
    #[must_use]
    pub const fn new(
        name: MapName,
        start: StartView,
        style: StyleName,
        sharing: ProfileRef,
    ) -> Self {
        Self {
            name,
            start,
            layers: Vec::new(),
            style,
            sharing,
            limit: LayerLimit::standard(),
        }
    }

    /// A map read back from a store: its layers are the ones that were checked when they were added, so they are not asked
    /// again (a limit lowered since must not make a stored map unreadable).
    #[must_use]
    pub const fn kept(
        name: MapName,
        start: StartView,
        style: StyleName,
        sharing: ProfileRef,
        layers: Vec<LayerRef>,
    ) -> Self {
        Self {
            name,
            start,
            layers,
            style,
            sharing,
            limit: LayerLimit::standard(),
        }
    }

    /// The same map under another layer limit (from the settings profile of the seat).
    #[must_use]
    pub const fn with_limit(mut self, limit: LayerLimit) -> Self {
        self.limit = limit;
        self
    }

    /// Gives the map another name.
    pub fn rename(&mut self, name: MapName) {
        self.name = name;
    }

    /// Opens the map at another view.
    pub const fn restart(&mut self, start: StartView) {
        self.start = start;
    }

    /// Draws the map in another style (by name).
    pub fn restyle(&mut self, style: StyleName) {
        self.style = style;
    }

    /// Names another sharing profile (data; this module never evaluates it).
    pub fn reshare(&mut self, sharing: ProfileRef) {
        self.sharing = sharing;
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

    /// The rights profile (the released profile key) that says who may see the map.
    #[must_use]
    pub const fn sharing(&self) -> &ProfileRef {
        &self.sharing
    }

    /// The layers in drawing order.
    #[must_use]
    pub fn layers(&self) -> &[LayerRef] {
        &self.layers
    }

    /// Puts `layer` on top under `id` when the layer says it may be here ([`Layer::check`]) and the id is free.
    pub fn add_layer(&mut self, id: LayerId, layer: Box<dyn Layer>) -> Verdict {
        if self.position(id).is_some() {
            return Ruling::No(Refusal::new(MapCode::DuplicateLayer));
        }
        if !self.limit.allows_one_more(self.layers.len()) {
            return Ruling::No(Refusal::new(MapCode::TooManyLayers));
        }
        match layer.check(self) {
            Ruling::Yes(()) => {
                self.layers.push(LayerRef::new(id, layer));
                Ruling::Yes(())
            }
            other => other,
        }
    }

    /// Takes the layer `id` out.
    pub fn remove_layer(&mut self, id: LayerId) -> Verdict {
        match self.position(id) {
            Some(at) => {
                self.layers.remove(at);
                Ruling::Yes(())
            }
            None => Ruling::No(Refusal::new(MapCode::NoSuchLayer)),
        }
    }

    /// Moves the layer `id` to `position` (0 = bottom).
    pub fn move_layer(&mut self, id: LayerId, position: usize) -> Verdict {
        let Some(at) = self.position(id) else {
            return Ruling::No(Refusal::new(MapCode::NoSuchLayer));
        };
        if position >= self.layers.len() {
            return Ruling::No(Refusal::new(MapCode::BadPosition));
        }
        let layer = self.layers.remove(at);
        self.layers.insert(position, layer);
        Ruling::Yes(())
    }

    fn position(&self, id: LayerId) -> Option<usize> {
        self.layers.iter().position(|held| held.id() == id)
    }
}
