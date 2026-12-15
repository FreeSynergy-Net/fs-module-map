//! A map as a record of the form `rows` or `single-record`.
//!
//! Pattern: Adapter (Projection) - the map of the port as a `RecordView` by the field names of `catalog/forms.json`; the module
//! delivers the values as text, the revision as the token of the contract, and lists what it offers on the record.

use fs_kernel_interfaces::module::{RecordView, Value};
use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::StoredMap;

use crate::forms::{COMMAND_LAYER_ADD, COMMAND_LAYER_MOVE, COMMAND_LAYER_REMOVE, COMMAND_UPDATE};
use crate::revision::token_of;

fn value(path: &str, text: &str) -> Value {
    Value::new(path, text)
}

fn shell(stored: &StoredMap, values: Vec<Value>, may: &[&str]) -> RecordView {
    let mut view = RecordView::default();
    stored.id.to_string().clone_into(&mut view.id);
    view.values = values;
    view.revision = token_of(stored.revision);
    view.may = may.iter().map(|m| (*m).to_owned()).collect();
    view
}

/// The line of a map in the list: name, style, how many layers and when it changed.
#[must_use]
pub(crate) fn row(stored: &StoredMap) -> RecordView {
    shell(
        stored,
        vec![
            value("name", stored.map.name().as_str()),
            value("style", stored.map.style().as_str()),
            value("layers", &stored.map.layers().len().to_string()),
            value("updated", &stored.updated.to_rfc3339().unwrap_or_default()),
        ],
        &[COMMAND_UPDATE],
    )
}

/// The whole map: name, style, sharing, the view and one `layer` value per layer in the drawing order (`<id> <kind>`).
#[must_use]
pub(crate) fn whole(stored: &StoredMap) -> RecordView {
    let map = &stored.map;
    let start = map.start();
    let mut values = vec![
        value("name", map.name().as_str()),
        value("style", map.style().as_str()),
        value("sharing", map.sharing().name()),
        value("lat", &start.centre().lat().to_string()),
        value("lon", &start.centre().lon().to_string()),
        value("zoom", &start.zoom().level().to_string()),
    ];
    for held in map.layers() {
        values.push(value(
            "layer",
            &format!("{} {}", held.id(), held.layer().kind()),
        ));
    }
    shell(
        stored,
        values,
        &[
            COMMAND_UPDATE,
            COMMAND_LAYER_ADD,
            COMMAND_LAYER_REMOVE,
            COMMAND_LAYER_MOVE,
        ],
    )
}
