//! A region as the content of its record, and back.
//!
//! Pattern: Memento - the ONE form both stores keep: an AS2-shaped JSON value (`area`, `zooms`, `source`, `state`). The state is
//! its own record (`StateRecord`), rebuilt by the registry of states. Numbers of tiles and bytes are exact decimal text.

use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_types::contract_name::CheckedName;
use fs_tiles::{RegionName, TileLimits, Zoom, ZoomRange};
use serde_json::{Map as Object, Value, json};

use crate::{
    FieldName, FieldValue, OfflineRegion, RecordLimit, RegionId, SourceName, StateKinds,
    StateRecord, StoreProblem,
};

/// The AS2 type of a stored region.
pub const REGION_TYPE: &str = "OfflineRegion";
/// The media type of the content of a region record.
pub const REGION_MEDIA_TYPE: &str = "application/vnd.freesynergy.region+json";

/// The content of the record of `region`.
///
/// # Errors
/// [`StoreProblem::TooLarge`]: the content is bigger than `limit`.
pub fn to_value(region: &OfflineRegion, limit: RecordLimit) -> Result<Value, StoreProblem> {
    let area = region.area();
    let zooms = region.zooms();
    let record = region.state().to_as2();
    let mut fields = Object::new();
    for (name, value) in record.fields() {
        fields.insert(
            name.to_string(),
            match value {
                FieldValue::Text(t) => json!(t),
                FieldValue::Number(n) => json!(n),
            },
        );
    }
    let value = json!({
        "id": region.id().to_string(),
        "area": {
            "west": area.west().degrees(),
            "south": area.south().degrees(),
            "east": area.east().degrees(),
            "north": area.north().degrees(),
        },
        "zooms": { "min": zooms.min().level(), "max": zooms.max().level() },
        "source": region.source().as_str(),
        "state": { "name": record.name().as_str(), "fields": Value::Object(fields) },
    });
    let size = serde_json::to_vec(&value).map_or(usize::MAX, |bytes| bytes.len());
    if limit.allows(size) {
        Ok(value)
    } else {
        Err(StoreProblem::TooLarge)
    }
}

/// The region a record holds, named `name`; its state is read through `states`.
///
/// # Errors
/// [`StoreProblem::Damaged`]: any part is missing, of the wrong shape, or of a state no reader is registered for.
pub fn from_value(
    name: &str,
    value: &Value,
    states: &StateKinds,
) -> Result<OfflineRegion, StoreProblem> {
    let damaged = || StoreProblem::Damaged;
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(damaged)
        .and_then(|t| RegionId::parse(t).map_err(|_| damaged()))?;
    let area = value.get("area").ok_or_else(damaged)?;
    let edge = |key: &str| area.get(key).and_then(Value::as_f64).ok_or_else(damaged);
    let bounds = Bounds::new(
        Longitude::new(edge("west")?).map_err(|_| damaged())?,
        Latitude::new(edge("south")?).map_err(|_| damaged())?,
        Longitude::new(edge("east")?).map_err(|_| damaged())?,
        Latitude::new(edge("north")?).map_err(|_| damaged())?,
    )
    .map_err(|_| damaged())?;
    let zooms = value.get("zooms").ok_or_else(damaged)?;
    let limits = TileLimits::default();
    let level = |key: &str| {
        zooms
            .get(key)
            .and_then(Value::as_u64)
            .and_then(|z| u8::try_from(z).ok())
            .ok_or_else(damaged)
            .and_then(|z| Zoom::new(z, &limits).map_err(|_| damaged()))
    };
    let range = ZoomRange::new(level("min")?, level("max")?).map_err(|_| damaged())?;
    let source = value
        .get("source")
        .and_then(Value::as_str)
        .ok_or_else(damaged)
        .and_then(|t| SourceName::parse(t).map_err(|_| damaged()))?;
    let state = value.get("state").ok_or_else(damaged)?;
    let state_name = state
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(damaged)
        .and_then(|t| crate::StateName::parse(t).map_err(|_| damaged()))?;
    let mut record = StateRecord::new(state_name);
    for (key, field) in state
        .get("fields")
        .and_then(Value::as_object)
        .ok_or_else(damaged)?
    {
        let field_name = FieldName::parse(key).map_err(|_| damaged())?;
        let field = match field {
            Value::String(text) => FieldValue::Text(text.clone()),
            Value::Number(number) => FieldValue::Number(number.as_f64().ok_or_else(damaged)?),
            _ => return Err(damaged()),
        };
        record = record.with(field_name, field);
    }
    let state = states.from_as2(&record).map_err(|_| damaged())?;
    Ok(OfflineRegion::kept(
        id,
        RegionName::new(name).map_err(|_| damaged())?,
        bounds,
        range,
        source,
        state,
    ))
}
