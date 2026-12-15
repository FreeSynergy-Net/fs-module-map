//! What the module says about itself, and the refusals it speaks.
//!
//! Pattern: Adapter - the names of `catalog/forms.json` and `catalog/commands.json` as constants, and the `Refusal` of the module
//! contract (`fs_kernel_interfaces::module`) as one function; the wrapper adds the prefix `form-source-`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::forms::parse_key;
use fs_kernel_interfaces::module::{NamedKind, Refusal};

/// Who the service says it is in `hello`: the module name and the contract.
pub const PROVIDER: &str = "map";
/// The module name of the socket and the data folder (`map.sock`).
pub const PROGRAM: &str = "map";
/// The level of `FormSource` this core says: 1 = page and invoke (nothing is logged for taking back yet).
pub const LEVEL: u32 = 1;
/// The list of maps; `catalog/forms.json` declares it as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// One map as a whole (scope = its id); declared as `1.2.0`.
pub const FORM_RECORD: &str = "single-record@1.2.0";
/// `map.list`: the caller's own maps, a page.
pub const COMMAND_LIST: &str = "map.list";
/// `map.get`: one map by id (read).
pub const COMMAND_GET: &str = "map.get";
/// `map.create`: a new map.
pub const COMMAND_CREATE: &str = "map.create";
/// `map.update`: name, view, style or sharing profile of a map (with the revision it was read at).
pub const COMMAND_UPDATE: &str = "map.update";
/// `layer.add`: a layer on top of a map.
pub const COMMAND_LAYER_ADD: &str = "layer.add";
/// `layer.remove`: a layer out of a map.
pub const COMMAND_LAYER_REMOVE: &str = "layer.remove";
/// `layer.move`: a layer to a position of the drawing order.
pub const COMMAND_LAYER_MOVE: &str = "layer.move";

/// `region.list`: the caller's own offline regions, a page.
pub const COMMAND_REGION_LIST: &str = "region.list";
/// `region.get`: one region by id (read).
pub const COMMAND_REGION_GET: &str = "region.get";
/// `region.plan`: the number of tiles of an area and zooms; nothing is asked and nothing is written.
pub const COMMAND_REGION_PLAN: &str = "region.plan";
/// `region.create`: the wish for a new offline region.
pub const COMMAND_REGION_CREATE: &str = "region.create";
/// `region.download`: records that the region is to be downloaded now (the host runs it).
pub const COMMAND_REGION_DOWNLOAD: &str = "region.download";
/// `region.cancel`: stops a planned or running order.
pub const COMMAND_REGION_CANCEL: &str = "region.cancel";
/// `region.retry`: runs a failed or cancelled order again.
pub const COMMAND_REGION_RETRY: &str = "region.retry";
/// `region.remove`: removes a region record that is not downloading.
pub const COMMAND_REGION_REMOVE: &str = "region.remove";
/// `region.progress`: the host tells how far the download is.
pub const COMMAND_REGION_PROGRESS: &str = "region.progress";
/// `region.finished`: the host tells that the download is complete and kept as a file.
pub const COMMAND_REGION_FINISHED: &str = "region.finished";
/// `region.failed`: the host tells that the download failed, with a code.
pub const COMMAND_REGION_FAILED: &str = "region.failed";

/// Which of its forms a key names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Served {
    /// `rows@1.0`: the list.
    Rows,
    /// `single-record@1.2`: one map.
    Record,
}

/// The form a key `name@x.y` or `name@x.y.z` names (the patch does not count), if this module draws it.
pub(crate) fn served(form: &str) -> Option<Served> {
    let (name, v) = parse_key(form)?;
    match (name, v.major, v.minor) {
        ("rows", 1, 0) => Some(Served::Rows),
        ("single-record", 1, 2) => Some(Served::Record),
        _ => None,
    }
}

/// A refusal of `kind` with a reason for people (the status is the kind's).
pub(crate) fn refuse(kind: &'static NamedKind, detail: impl AsRef<str>) -> Refusal {
    Refusal::saying(&kind, detail.as_ref())
}
