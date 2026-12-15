//! The arguments of the region commands: their names, and the wire text turned into typed values once.
//!
//! Pattern: Parse, don't validate - the text of the wire becomes `RegionId`, counts, area and zoom range here, with the check inside.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_interfaces::module::{Invocation, Refusal};
use fs_map_module::RegionId;
use fs_tiles::{Zoom, ZoomRange};

use crate::args::{bad, number};
use crate::commands::given;

pub(crate) const LIST_ARGS: [&str; 2] = ["cursor", "limit"];
pub(crate) const ID_ARG: [&str; 1] = ["id"];
pub(crate) const AREA_ARGS: [&str; 6] = [
    "area.west",
    "area.south",
    "area.east",
    "area.north",
    "zoom.min",
    "zoom.max",
];
pub(crate) const CREATE_ARGS: [&str; 8] = [
    "name",
    "source",
    "area.west",
    "area.south",
    "area.east",
    "area.north",
    "zoom.min",
    "zoom.max",
];
pub(crate) const PROGRESS_ARGS: [&str; 3] = ["id", "tiles", "bytes"];
pub(crate) const FINISHED_ARGS: [&str; 5] =
    ["id", "file.iri", "file.sha256", "file.media-type", "bytes"];
pub(crate) const FAILED_ARGS: [&str; 2] = ["id", "code"];

/// The region a call names: `record` or the argument `id`.
pub(crate) fn region_target(c: &Invocation, id: Option<&String>) -> Result<RegionId, Refusal> {
    let given = |t: Option<&str>| {
        t.map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let one = match (given(c.record.as_deref()), given(id.map(String::as_str))) {
        (Some(r), Some(a))
            if r.trim_start_matches("urn:uuid:") != a.trim_start_matches("urn:uuid:") =>
        {
            return Err(bad("id", "`record` and `id` name different regions"));
        }
        (Some(t), _) | (None, Some(t)) => t,
        (None, None) => return Err(bad("id", "is missing (or the record)")),
    };
    RegionId::parse(&one).map_err(|_| bad("id", "is no id of a region"))
}

pub(crate) fn count(field: &str, text: Option<&str>) -> Result<u64, Refusal> {
    text.ok_or_else(|| bad(field, "is missing"))?
        .parse()
        .map_err(|_| bad(field, "is a whole number"))
}

/// The area and the zoom range the arguments say, the zoom checked against the limits handed in.
pub(crate) fn area_of(
    got: &BTreeMap<String, String>,
    ceiling: &fs_tiles::TileLimits,
) -> Result<(Bounds, ZoomRange), Refusal> {
    let edge = |field: &str| {
        number(
            field,
            given(got, field).ok_or_else(|| bad(field, "is missing"))?,
        )
    };
    let wrong = |field: &str| bad(field, "is no coordinate");
    let area = Bounds::new(
        Longitude::new(edge("area.west")?).map_err(|_| wrong("area.west"))?,
        Latitude::new(edge("area.south")?).map_err(|_| wrong("area.south"))?,
        Longitude::new(edge("area.east")?).map_err(|_| wrong("area.east"))?,
        Latitude::new(edge("area.north")?).map_err(|_| wrong("area.north"))?,
    )
    .map_err(|_| bad("area", "has its south edge north of its north edge"))?;
    let zoom = |field: &str| -> Result<Zoom, Refusal> {
        let level = count(field, given(got, field))?;
        let level = u8::try_from(level).map_err(|_| bad(field, "is out of range"))?;
        Zoom::new(level, ceiling).map_err(|_| bad(field, "is out of range"))
    };
    let range = ZoomRange::new(zoom("zoom.min")?, zoom("zoom.max")?)
        .map_err(|_| bad("zoom", "has its lowest level above its highest"))?;
    Ok((area, range))
}
