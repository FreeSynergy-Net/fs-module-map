//! The description of the four types of the module: what a generated frontend is told (ADR 0066).
//!
//! Pattern: Registry entry (trait first) - [`MapType`], [`TilesLayerType`], [`PlacesLayerType`] and [`RegionType`] implement
//! `DescribesType` from `fs-types`, so `TypeRegistry::register::<T>()` puts them in the catalog the module serves. Labels are
//! the words of `texts/` (`map.*`, `layer.*`, `region.*`). Deviation: unit structs instead of the record types of
//! `fs-map-module` themselves (that crate does not depend on `fs-types`); the fields are the ones the forms and records serve.

use fs_types::{BasicType, DescribesType, FieldDescription, TypeDescription};

use crate::forms::PROGRAM;

/// The name of the type of a saved map in the catalog.
pub const MAP: &str = "Map";
/// The name of the type of a tiles layer in the catalog.
pub const TILES_LAYER: &str = "TilesLayer";
/// The name of the type of a places layer in the catalog.
pub const PLACES_LAYER: &str = "PlacesLayer";
/// The name of the type of an offline region in the catalog.
pub const OFFLINE_REGION: &str = "OfflineRegion";

const AREA_EDGES: [(&str, &str); 4] = [
    ("west", "layer.west"),
    ("south", "layer.south"),
    ("east", "layer.east"),
    ("north", "layer.north"),
];

fn field(name: &str, basic: BasicType, label: &str) -> FieldDescription {
    FieldDescription::new(name, basic).label(label)
}

fn with_area(mut description: TypeDescription) -> TypeDescription {
    for (name, label) in AREA_EDGES {
        description = description.field(field(name, BasicType::Text, label));
    }
    description
}

/// A saved map as a data type: the fields of the forms `rows` and `single-record`.
pub struct MapType;

impl DescribesType for MapType {
    fn describe() -> TypeDescription {
        TypeDescription::new(MAP, PROGRAM, "OGC OWS Context map", "map")
            .field(field("name", BasicType::Text, "map.name"))
            .field(field("style", BasicType::Key, "map.style"))
            .field(field("sharing", BasicType::Key, "map.sharing"))
            .field(field("lat", BasicType::Text, "map.lat"))
            .field(field("lon", BasicType::Text, "map.lon"))
            .field(field("zoom", BasicType::Whole, "map.zoom"))
            .field(field("layers", BasicType::Whole, "map.layers"))
            .field(field("layer", BasicType::Text, "layer.kind").multiple())
            .field(field("updated", BasicType::DateTime, "map.updated"))
    }
}

/// A layer of map tiles as a data type.
pub struct TilesLayerType;

impl DescribesType for TilesLayerType {
    fn describe() -> TypeDescription {
        TypeDescription::new(
            TILES_LAYER,
            PROGRAM,
            "A layer drawn from a tile source",
            "layer",
        )
        .field(field("source", BasicType::Key, "layer.source"))
    }
}

/// A layer of places as a data type: a stored query, resolved by the viewer with the viewer's own rights.
pub struct PlacesLayerType;

impl DescribesType for PlacesLayerType {
    fn describe() -> TypeDescription {
        let description = TypeDescription::new(
            PLACES_LAYER,
            PROGRAM,
            "A layer of places, a stored query",
            "layer",
        )
        .field(field("kind", BasicType::Key, "layer.place-kind"))
        .field(field("group", BasicType::Reference, "layer.group"));
        with_area(description)
    }
}

/// An offline region as a data type: the wish of the person to have an area at some zooms without a network.
pub struct RegionType;

impl DescribesType for RegionType {
    fn describe() -> TypeDescription {
        let description = TypeDescription::new(
            OFFLINE_REGION,
            PROGRAM,
            "An offline map region, the wish and its state",
            "region",
        )
        .field(field("name", BasicType::Text, "region.name"))
        .field(field("source", BasicType::Key, "region.source"))
        .field(field("zoomMin", BasicType::Whole, "region.zoom-min"))
        .field(field("zoomMax", BasicType::Whole, "region.zoom-max"))
        .field(field("state", BasicType::Choice, "region.state").choices(&[
            "planned",
            "downloading",
            "ready",
            "failed",
            "cancelled",
        ]))
        .field(field("tiles", BasicType::Whole, "region.tiles"))
        .field(field("bytes", BasicType::Whole, "region.bytes"))
        .field(field("code", BasicType::Key, "region.code"));
        with_area(description)
    }
}
