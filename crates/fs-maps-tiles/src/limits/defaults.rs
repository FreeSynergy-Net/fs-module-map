//! The shipped defaults, read from `catalog/settings.toml`.
//!
//! Pattern: Adapter – the settings declarations onto [`TileLimitValues`].

use toml::{Table, Value};

use super::TileLimitValues;

/// The declaration file this crate ships.
const CATALOG: &str = include_str!("../../catalog/settings.toml");

/// The default of every declaration; `None` if one is missing or of another type.
pub(super) fn shipped() -> Option<TileLimitValues> {
    let file: Table = CATALOG.parse().ok()?;
    let settings = file.get("setting")?.as_array()?;
    let default = |name: &str| -> Option<u64> {
        let key = format!("fs.tiles.limit.{name}");
        let entry = settings
            .iter()
            .find(|s| s.get("key").and_then(Value::as_str) == Some(key.as_str()))?;
        u64::try_from(entry.get("schema")?.get("default")?.as_integer()?).ok()
    };
    Some(TileLimitValues {
        tile_bytes: default("tile-bytes")?,
        directory_bytes: default("directory-bytes")?,
        directory_budget: default("directory-budget")?,
        in_flight: u8::try_from(default("in-flight")?).ok()?,
        max_zoom: u8::try_from(default("max-zoom")?).ok()?,
    })
}
