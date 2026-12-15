//! The one rule "this layer is in the map already".
//!
//! Pattern: Specification - a layer repeats another when both write themselves into the same stored form; the rule stands once
//! here, so no kind of layer copies it.

use fs_kernel_decision::Ruling;

use crate::{Layer, Map, MapCode, Refusal, Verdict};

/// Yes when no layer of `map` has the same stored form as `layer`; otherwise no (`duplicate-layer`).
pub(crate) fn not_repeated(layer: &dyn Layer, map: &Map) -> Verdict {
    let own = layer.to_as2();
    if map.layers().iter().any(|held| held.layer().to_as2() == own) {
        Ruling::No(Refusal::new(MapCode::DuplicateLayer))
    } else {
        Ruling::Yes(())
    }
}
