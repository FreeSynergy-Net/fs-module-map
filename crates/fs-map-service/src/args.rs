//! The text arguments of a command, and the map a call names.
//!
//! Pattern: Parameter Object - the arguments by path, nothing else taken and nothing twice; an unknown or doubled one is a refusal with
//! its field and reason, never dropped. The reason names the field, never the value (a value may be a coordinate).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_kernel_interfaces::module::{Invocation, Refusal, Value};
use fs_map_module::{LayerId, MapId};

use crate::forms::refuse;
use fs_kernel_interfaces::module::kinds;

/// The arguments `map.list` takes.
pub(crate) const LIST_ARGS: [&str; 2] = ["cursor", "limit"];
/// The arguments `map.get` takes.
pub(crate) const GET_ARGS: [&str; 1] = ["id"];
/// The arguments `map.create` takes.
pub(crate) const CREATE_ARGS: [&str; 6] = ["name", "lat", "lon", "zoom", "style", "sharing"];
/// The arguments `map.update` takes.
pub(crate) const UPDATE_ARGS: [&str; 7] = ["id", "name", "lat", "lon", "zoom", "style", "sharing"];
/// The arguments `layer.remove` takes.
pub(crate) const REMOVE_ARGS: [&str; 2] = ["id", "layer"];
/// The arguments `layer.move` takes.
pub(crate) const MOVE_ARGS: [&str; 3] = ["id", "layer", "position"];
/// The arguments of `layer.add` that are no field of the layer: the map and the kind.
pub(crate) const ADD_HEAD: [&str; 2] = ["id", "kind"];

pub(crate) fn bad(field: &str, why: impl std::fmt::Display) -> Refusal {
    refuse(kinds::BAD_ARGUMENTS, format!("{field}: {why}"))
}

/// The text values by path; a path that is not allowed or that comes twice is refused with the reason. `allowed` says whether a
/// path is taken.
pub(crate) fn collect(
    args: &[Value],
    allowed: impl Fn(&str) -> bool,
    list: &str,
) -> Result<BTreeMap<String, String>, Refusal> {
    let mut got = BTreeMap::new();
    for a in args {
        if !allowed(a.path.as_str()) {
            return Err(bad(&a.path, format!("unknown argument (allowed: {list})")));
        }
        if got.insert(a.path.clone(), a.text.clone()).is_some() {
            return Err(bad(&a.path, "given twice"));
        }
    }
    Ok(got)
}

/// The text values of exactly the paths in `allowed`.
pub(crate) fn only(args: &[Value], allowed: &[&str]) -> Result<BTreeMap<String, String>, Refusal> {
    collect(args, |p| allowed.contains(&p), &allowed.join(", "))
}

/// The map a call names: `record` or the argument `id` (the same one; a `urn:uuid:` in front does not count).
///
/// # Errors
/// Both name different maps, none is named, or the text is no id.
pub(crate) fn target(c: &Invocation, id: Option<&String>) -> Result<MapId, Refusal> {
    let given = |t: Option<&str>| {
        t.map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let one = match (given(c.record.as_deref()), given(id.map(String::as_str))) {
        (Some(r), Some(a))
            if r.trim_start_matches("urn:uuid:") != a.trim_start_matches("urn:uuid:") =>
        {
            return Err(bad("id", "`record` and `id` name different maps"));
        }
        (Some(t), _) | (None, Some(t)) => t,
        (None, None) => return Err(bad("id", "is missing (or the record)")),
    };
    MapId::parse(&one).map_err(|_| bad("id", "is no id of a map"))
}

/// The layer a call names by the argument `layer`.
pub(crate) fn layer_of(text: Option<&String>) -> Result<LayerId, Refusal> {
    let text = text.ok_or_else(|| bad("layer", "is missing"))?;
    LayerId::parse(text).map_err(|_| bad("layer", "is no id of a layer"))
}

/// A number the text says (`field` names it in a refusal; the value is never repeated).
pub(crate) fn number(field: &str, text: &str) -> Result<f64, Refusal> {
    text.trim().parse().map_err(|_| bad(field, "is a number"))
}
