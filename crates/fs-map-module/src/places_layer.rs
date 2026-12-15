//! The layer of places, as a stored query.
//!
//! Pattern: Strategy (a kind of `Layer`) - stores the QUERY only; the viewer's own request resolves it with the viewer's own
//! rights. This module never calls the place module (no second door path, no confused deputy).

use fs_geo::Bounds;
use fs_kernel_registry::Keyed;
use fs_types::Reference;
use fs_types::contract_name::CheckedName;
use fs_types::contract_name::KindName;

use crate::{Layer, LayerKind, LayerReader, LayerRecord, Map, Refusal, Verdict};

/// The kind name of [`PlacesLayer`].
static KIND: LayerKind = LayerKind::fixed("layer.places");

/// Pattern: Value Object - what a places layer asks for: places of a kind, in a group (by the group's reference), inside an area. Kind and group may be
/// left open; the area is always there.
#[derive(Clone, Debug)]
pub struct PlacesQuery {
    kind: Option<KindName>,
    group: Option<Reference>,
    area: Bounds,
}

impl PlacesQuery {
    /// A query for `area`, narrowed by `kind` and `group` when they are given.
    #[must_use]
    pub const fn new(kind: Option<KindName>, group: Option<Reference>, area: Bounds) -> Self {
        Self { kind, group, area }
    }

    /// The kind of place asked for, if narrowed.
    #[must_use]
    pub const fn kind(&self) -> Option<&KindName> {
        self.kind.as_ref()
    }

    /// The group asked for, if narrowed: the group's reference (its record), never its name.
    #[must_use]
    pub const fn group(&self) -> Option<&Reference> {
        self.group.as_ref()
    }

    /// The area.
    #[must_use]
    pub const fn area(&self) -> &Bounds {
        &self.area
    }
}

/// Pattern: Strategy - a layer that is a stored query over places.
#[derive(Clone, Debug)]
pub struct PlacesLayer {
    query: PlacesQuery,
}

impl PlacesLayer {
    /// A places layer of `query`.
    #[must_use]
    pub const fn new(query: PlacesQuery) -> Self {
        Self { query }
    }

    /// The stored query.
    #[must_use]
    pub const fn query(&self) -> &PlacesQuery {
        &self.query
    }
}

impl Layer for PlacesLayer {
    fn kind(&self) -> LayerKind {
        KIND.clone()
    }

    fn check(&self, _map: &Map) -> Verdict {
        todo!("MP-2: a valid query, not a duplicate of another places layer of the map")
    }

    fn to_as2(&self) -> LayerRecord {
        todo!("MP-2: kind, group, area edges")
    }
}

/// Pattern: Strategy in a Registry - reads `layer.places` records.
#[derive(Clone, Copy, Debug)]
pub struct PlacesLayerReader;

impl Keyed for PlacesLayerReader {
    fn key(&self) -> &str {
        KIND.as_str()
    }
}

impl LayerReader for PlacesLayerReader {
    fn read(&self, _record: &LayerRecord) -> Result<Box<dyn Layer>, Refusal> {
        todo!("MP-2: the query fields as objects")
    }
}
