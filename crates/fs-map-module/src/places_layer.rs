//! The layer of places, as a stored query.
//!
//! Pattern: Strategy (a kind of `Layer`) - stores the QUERY only; the viewer's own request resolves it with the viewer's own
//! rights. This module never calls the place module (no second door path, no confused deputy).

use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_decision::Ruling;
use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::contract_name::KindName;
use fs_kernel_types::{BasicValue, Reference};

use crate::repeated::not_repeated;
use crate::{
    FieldName, FieldValue, Layer, LayerKind, LayerReader, LayerRecord, Map, MapCode, Refusal,
    Verdict,
};

/// The kind name of [`PlacesLayer`].
static KIND: LayerKind = LayerKind::fixed("layer.places");
static KIND_FIELD: FieldName = FieldName::fixed("place-kind");
static GROUP: FieldName = FieldName::fixed("group");
static WEST: FieldName = FieldName::fixed("area.west");
static SOUTH: FieldName = FieldName::fixed("area.south");
static EAST: FieldName = FieldName::fixed("area.east");
static NORTH: FieldName = FieldName::fixed("area.north");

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

    /// Whether the area has an extent: not a line or a point (an edge equal to its opposite). The one rule of a valid query
    /// this module owns; whether places exist there is the viewer's request, not ours.
    #[must_use]
    pub fn has_extent(&self) -> bool {
        let area = &self.area;
        area.west().degrees().to_bits() != area.east().degrees().to_bits()
            && area.south().degrees().to_bits() != area.north().degrees().to_bits()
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

    /// A valid query (the area has an extent) that no places layer of the map holds already. It never asks the place module.
    fn check(&self, map: &Map) -> Verdict {
        if !self.query.has_extent() {
            return Ruling::No(Refusal::new(MapCode::BadQuery));
        }
        not_repeated(self, map)
    }

    fn to_as2(&self) -> LayerRecord {
        let area = self.query.area();
        let mut record = LayerRecord::new(KIND.clone());
        if let Some(kind) = self.query.kind() {
            record = record.with(
                KIND_FIELD.clone(),
                FieldValue::Text(kind.as_str().to_owned()),
            );
        }
        if let Some(group) = self.query.group() {
            record = record.with(GROUP.clone(), FieldValue::Text(group.canonical()));
        }
        record
            .with(WEST.clone(), FieldValue::Number(area.west().degrees()))
            .with(SOUTH.clone(), FieldValue::Number(area.south().degrees()))
            .with(EAST.clone(), FieldValue::Number(area.east().degrees()))
            .with(NORTH.clone(), FieldValue::Number(area.north().degrees()))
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
    fn read(&self, record: &LayerRecord) -> Result<Box<dyn Layer>, Refusal> {
        let bad = || Refusal::new(MapCode::BadRecord);
        let number = |name: &FieldName| match record.get(name) {
            Some(FieldValue::Number(n)) => Ok(*n),
            // A command hands the edges in as text; a store hands them back as numbers: both are read here, once.
            Some(FieldValue::Text(t)) => t.trim().parse::<f64>().map_err(|_| bad()),
            _ => Err(bad()),
        };
        let text = |name: &FieldName| match record.get(name) {
            Some(FieldValue::Text(t)) => Ok(Some(t.as_str())),
            None => Ok(None),
            Some(_) => Err(bad()),
        };
        let kind = text(&KIND_FIELD)?
            .map(|t| KindName::parse(t).map_err(|_| bad()))
            .transpose()?;
        let group = text(&GROUP)?
            .map(|t| Reference::parse(t).map_err(|_| bad()))
            .transpose()?;
        let area = Bounds::new(
            Longitude::new(number(&WEST)?).map_err(|_| bad())?,
            Latitude::new(number(&SOUTH)?).map_err(|_| bad())?,
            Longitude::new(number(&EAST)?).map_err(|_| bad())?,
            Latitude::new(number(&NORTH)?).map_err(|_| bad())?,
        )
        .map_err(|_| bad())?;
        Ok(Box::new(PlacesLayer::new(PlacesQuery::new(
            kind, group, area,
        ))))
    }
}
