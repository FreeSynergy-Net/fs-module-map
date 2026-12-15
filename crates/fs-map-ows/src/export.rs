//! The export of a map as a context.
//!
//! Pattern: Visitor-like reader - walks the layers of a map and writes the tiles layers; it writes names only (no URL, no key,
//! no sharing profile) and does not touch the map.
use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::{FieldName, FieldValue, LayerKind, Map, SourceName, Visibility};
use serde_json::{Value, json};

use crate::source::SCHEME;

static TILES: LayerKind = LayerKind::fixed("layer.tiles");
static SOURCE: FieldName = FieldName::fixed("source");

/// The OWS Context offering code of tiles addressed by z/x/y (OGC 14-055 OWC `GeoJSON`, requirement `xyz`).
const OFFERING_XYZ: &str = "http://www.opengis.net/spec/owc-geojson/1.0/req/xyz";

/// Pattern: Value Object - the written context and how many layers of other kinds were left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exported {
    /// The OWS Context JSON text.
    pub json: String,
    /// The layers that are not tiles layers (they have no OWS Context form here).
    pub left_out: usize,
}

fn source_of(map_layer: &fs_map_module::LayerRef) -> Option<SourceName> {
    let record = map_layer.layer().to_as2();
    if record.kind() != &TILES {
        return None;
    }
    match record.get(&SOURCE) {
        Some(FieldValue::Text(word)) => SourceName::parse(word).ok(),
        _ => None,
    }
}

/// Writes `map` as an OWS Context (`GeoJSON` encoding): names only.
#[must_use]
pub fn export(map: &Map) -> Exported {
    let mut features = Vec::new();
    let mut left_out = 0;
    for held in map.layers() {
        let Some(source) = source_of(held) else {
            left_out += 1;
            continue;
        };
        features.push(json!({
            "type": "Feature",
            "id": held.id().to_string(),
            "geometry": Value::Null,
            "properties": {
                "title": source.as_str(),
                "active": held.visibility() == Visibility::Shown,
                "offerings": [{
                    "code": OFFERING_XYZ,
                    "operations": [{"code": "GetTile", "href": format!("{SCHEME}{}", source.as_str())}],
                }],
            },
        }));
    }
    let start = map.start();
    let context = json!({
        "type": "FeatureCollection",
        "properties": {
            "title": map.name().as_str(),
            "style": map.style().as_str(),
            "view": {"lat": start.centre().lat(), "lon": start.centre().lon(), "zoom": start.zoom().level()},
        },
        "features": features,
    });
    Exported {
        json: context.to_string(),
        left_out,
    }
}
