//! The import of a context.
//!
//! Pattern: Facade over a Guard and a Builder - guard the bytes, parse the JSON once, turn it into our `Map`; nothing of the
//! foreign file stays but what became one of our types.
use fs_interfaces::object::ProfileRef;
use fs_kernel_types::GeoPoint;
use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::{LayerLimit, Map, MapName, StartView, StyleName};
use fs_tiles::{TileLimits, Zoom};
use serde_json::Value;

use crate::fields::{Obj, array, number, object, only, text};
use crate::{EnabledSources, OwsCode, OwsLimits, OwsRefusal, Skipped, layers, scan};

/// Pattern: Parameter Object - what the caller says about the map that is made: who may see it (the file never says), the
/// style and the view when the file names none.
#[derive(Clone, Debug)]
pub struct ImportContext {
    /// The sharing profile of the new map.
    pub sharing: ProfileRef,
    /// The style when the file names none.
    pub style: StyleName,
    /// The view when the file names none.
    pub view: StartView,
}

/// Pattern: Value Object - the result of an accepted file: the map and the layers that were left out.
#[derive(Debug)]
pub struct Imported {
    /// The map, with the layers whose source the person has enabled.
    pub map: Map,
    /// The layers left out and why.
    pub skipped: Vec<Skipped>,
}

fn refuse(code: OwsCode) -> OwsRefusal {
    OwsRefusal::new(code)
}

/// A WGS-84 position of `lat` and `lon`.
fn point(lat: f64, lon: f64) -> Result<GeoPoint, OwsRefusal> {
    GeoPoint::new(lat, lon, None, None).map_err(|_| refuse(OwsCode::BadCoordinate))
}

/// The centre of a `[west, south, east, north]` box.
fn bbox_centre(value: &Value) -> Result<GeoPoint, OwsRefusal> {
    let [w, s, e, n] = value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| refuse(OwsCode::BadShape))?
    else {
        return Err(refuse(OwsCode::BadShape));
    };
    let (w, s, e, n) = (number(w)?, number(s)?, number(e)?, number(n)?);
    // Both corners must be WGS-84 positions.
    point(s, w)?;
    point(n, e)?;
    if s > n {
        return Err(refuse(OwsCode::BadCoordinate));
    }
    // A box across the antimeridian has west > east; its centre is then on the other side.
    let lon = if w <= e {
        f64::midpoint(w, e)
    } else {
        wrap(f64::midpoint(w, e + 360.0))
    };
    point(f64::midpoint(s, n), lon)
}

fn wrap(lon: f64) -> f64 {
    if lon > 180.0 { lon - 360.0 } else { lon }
}

/// The `view` member: `{"lat", "lon", "zoom"}`.
fn view_of(value: &Value) -> Result<StartView, OwsRefusal> {
    let view = object(value)?;
    only(view, &["lat", "lon", "zoom"])?;
    let get = |key: &str| view.get(key).ok_or_else(|| refuse(OwsCode::BadShape));
    let centre = point(number(get("lat")?)?, number(get("lon")?)?)?;
    let level = get("zoom")?
        .as_u64()
        .and_then(|z| u8::try_from(z).ok())
        .ok_or_else(|| refuse(OwsCode::BadShape))?;
    let zoom = Zoom::new(level, &TileLimits::default()).map_err(|_| refuse(OwsCode::BadShape))?;
    Ok(StartView::new(centre, zoom))
}

/// The start view: the `view` member, else the centre of the box, else the caller's.
fn start_of(root: &Obj, properties: &Obj, fallback: StartView) -> Result<StartView, OwsRefusal> {
    if let Some(view) = properties.get("view") {
        return view_of(view);
    }
    match root.get("bbox") {
        Some(bbox) => Ok(StartView::new(bbox_centre(bbox)?, fallback.zoom())),
        None => Ok(fallback),
    }
}

/// Imports the context in `bytes`: untrusted foreign JSON. Nothing is fetched; a source of the file is only a name and is
/// taken only when `enabled` says the person enabled it (a layer of any other source is left out and reported).
///
/// # Errors
/// A code of [`OwsCode`]: the whole file is refused, nothing is imported.
pub fn import(
    bytes: &[u8],
    limits: &OwsLimits,
    enabled: &dyn EnabledSources,
    context: &ImportContext,
) -> Result<Imported, OwsRefusal> {
    let text_of = scan::guarded(bytes, limits)?;
    let value: Value = serde_json::from_str(text_of).map_err(|_| refuse(OwsCode::BadJson))?;
    let root = object(&value)?;
    only(root, &["type", "id", "bbox", "properties", "features"])?;
    if text(root, "type")? != Some("FeatureCollection") {
        return Err(refuse(OwsCode::BadShape));
    }
    text(root, "id")?;
    let properties = object(
        root.get("properties")
            .ok_or_else(|| refuse(OwsCode::BadShape))?,
    )?;
    only(
        properties,
        &["title", "lang", "updated", "view", "style", "links"],
    )?;
    text(properties, "lang")?;
    text(properties, "updated")?;
    let title = text(properties, "title")?.ok_or_else(|| refuse(OwsCode::BadShape))?;
    let name = MapName::new(title).map_err(|_| refuse(OwsCode::BadName))?;
    let style = match text(properties, "style")? {
        Some(word) => StyleName::parse(word).map_err(|_| refuse(OwsCode::BadName))?,
        None => context.style.clone(),
    };
    let start = start_of(root, properties, context.view)?;
    let features = array(root, "features")?.ok_or_else(|| refuse(OwsCode::BadShape))?;
    let read = layers::read(features, limits, enabled)?;
    let map = Map::kept(name, start, style, context.sharing.clone(), read.taken)
        .with_limit(LayerLimit::new(limits.layers()));
    Ok(Imported {
        map,
        skipped: read.skipped,
    })
}
