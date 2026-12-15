//! One kind of map layer.
//!
//! Pattern: Strategy - each kind of layer is one object behind this trait; a new kind is a new object and no existing file
//! changes (the drawers of the component are a second registry by the same kind name).

use std::fmt::Debug;

use crate::{LayerKind, LayerRecord, Map, Verdict};

/// Pattern: Strategy - one kind of map layer: the module checks and stores it, it never draws or fetches.
///
/// Tell, don't ask: the map tells a layer to check itself against the map and gets yes, no, or what is missing.
pub trait Layer: Debug + Send + Sync {
    /// The kind NAME, the key of the registry of readers here and of the drawers in the component.
    fn kind(&self) -> LayerKind;

    /// May this layer be in `map`? Covers ONLY what this module owns: not a duplicate, a well-formed source name, a valid
    /// stored query. It never claims that the source exists (that is shown at draw time) and never asks another module.
    fn check(&self, map: &Map) -> Verdict;

    /// Writes itself into its stored form; [`LayerKinds::from_as2`](crate::LayerKinds::from_as2) rebuilds it.
    fn to_as2(&self) -> LayerRecord;
}
