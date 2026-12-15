//! A map as the content of its record, and back.
//!
//! Pattern: Memento - the ONE form both stores keep: an AS2-shaped JSON value (`start`, `style`, `sharing`, and the ordered
//! `layers`, each a `MapLayer` object holding the flat stored form of its kind). The rules of reading stand here once, so the
//! memory store and the object store cannot differ. Primitives live only here, at the outer edge.

use fs_interfaces::object::ProfileRef;
use fs_kernel_types::GeoPoint;
use fs_kernel_types::contract_name::CheckedName;
use fs_tiles::{TileLimits, Zoom};
use serde_json::{Map as Object, Value, json};

use crate::{
    FieldName, FieldValue, LayerId, LayerKind, LayerKinds, LayerRecord, LayerRef, Map, MapName,
    RecordLimit, StartView, StoreProblem, StyleName, Visibility,
};

/// The AS2 type of a stored map.
pub const MAP_TYPE: &str = "Map";
/// The AS2 type of a stored layer.
pub const LAYER_TYPE: &str = "MapLayer";
/// The media type of the content of a map record.
pub const MEDIA_TYPE: &str = "application/vnd.freesynergy.map+json";

/// The content of the record of `map`.
///
/// # Errors
/// [`StoreProblem::TooLarge`]: the content is bigger than `limit` (nothing is kept then).
pub fn to_value(map: &Map, limit: RecordLimit) -> Result<Value, StoreProblem> {
    let start = map.start();
    let layers: Vec<Value> = map
        .layers()
        .iter()
        .map(|held| {
            let record = held.layer().to_as2();
            let mut fields = Object::new();
            for (name, value) in record.fields() {
                fields.insert(name.to_string(), field_value(value));
            }
            json!({
                "type": LAYER_TYPE,
                "id": held.id().to_string(),
                "kind": record.kind().as_str(),
                "visible": held.visibility() == Visibility::Shown,
                "fields": Value::Object(fields),
            })
        })
        .collect();
    let value = json!({
        "start": {
            "lat": start.centre().lat(),
            "lon": start.centre().lon(),
            "zoom": start.zoom().level(),
        },
        "style": map.style().as_str(),
        "sharing": map.sharing().name(),
        "layers": layers,
    });
    let size = serde_json::to_vec(&value).map_or(usize::MAX, |bytes| bytes.len());
    if limit.allows(size) {
        Ok(value)
    } else {
        Err(StoreProblem::TooLarge)
    }
}

fn field_value(value: &FieldValue) -> Value {
    match value {
        FieldValue::Text(text) => json!(text),
        FieldValue::Number(number) => json!(number),
    }
}

/// The map a record holds, named `name`; layers are read through `kinds`.
///
/// # Errors
/// [`StoreProblem::Damaged`]: any part is missing, of the wrong shape, or of a kind no reader is registered for. The refusal says
/// nothing of the content.
pub fn from_value(name: &str, value: &Value, kinds: &LayerKinds) -> Result<Map, StoreProblem> {
    let damaged = || StoreProblem::Damaged;
    let start = value.get("start").ok_or_else(damaged)?;
    let number = |key: &str| start.get(key).and_then(Value::as_f64).ok_or_else(damaged);
    let level = start
        .get("zoom")
        .and_then(Value::as_u64)
        .and_then(|z| u8::try_from(z).ok())
        .ok_or_else(damaged)?;
    let centre =
        GeoPoint::new(number("lat")?, number("lon")?, None, None).map_err(|_| damaged())?;
    // The zoom ceiling of the data default; a stored zoom above it is damage, not a reason to lose the map.
    let zoom = Zoom::new(level, &TileLimits::default()).map_err(|_| damaged())?;
    let text = |key: &str| value.get(key).and_then(Value::as_str).ok_or_else(damaged);
    let style = StyleName::parse(text("style")?).map_err(|_| damaged())?;
    let sharing = ProfileRef::named(text("sharing")?).map_err(|_| damaged())?;
    let mut layers = Vec::new();
    for layer in value
        .get("layers")
        .and_then(Value::as_array)
        .ok_or_else(damaged)?
    {
        layers.push(layer_of(layer, kinds)?);
    }
    Ok(Map::kept(
        MapName::new(name).map_err(|_| damaged())?,
        StartView::new(centre, zoom),
        style,
        sharing,
        layers,
    ))
}

fn layer_of(value: &Value, kinds: &LayerKinds) -> Result<LayerRef, StoreProblem> {
    let damaged = || StoreProblem::Damaged;
    if value.get("type").and_then(Value::as_str) != Some(LAYER_TYPE) {
        return Err(damaged());
    }
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(damaged)
        .and_then(|t| LayerId::parse(t).map_err(|_| damaged()))?;
    let kind = value
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(damaged)
        .and_then(|t| LayerKind::parse(t).map_err(|_| damaged()))?;
    let mut record = LayerRecord::new(kind);
    for (key, field) in value
        .get("fields")
        .and_then(Value::as_object)
        .ok_or_else(damaged)?
    {
        let name = FieldName::parse(key).map_err(|_| damaged())?;
        let field = match field {
            Value::String(text) => FieldValue::Text(text.clone()),
            Value::Number(number) => FieldValue::Number(number.as_f64().ok_or_else(damaged)?),
            _ => return Err(damaged()),
        };
        record = record.with(name, field);
    }
    let layer = kinds.from_as2(&record).map_err(|_| damaged())?;
    let visibility = match value.get("visible").and_then(Value::as_bool) {
        Some(false) => Visibility::Hidden,
        _ => Visibility::Shown,
    };
    Ok(LayerRef::new(id, layer).with_visibility(visibility))
}
