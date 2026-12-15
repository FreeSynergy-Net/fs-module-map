//! A refusal of the store, or of the map, as the refusal of the contract.
//!
//! Pattern: Adapter - a `StoreProblem` of the port `Maps` and a `Refusal` of the map as the `Refusal` of the module contract, each with
//! its status and a reason. No reason carries a coordinate, a start view or a name: only the code. Another person's map and an unknown
//! id give the very same refusal (the store says `NotFound` for both).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_decision::Why;
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::{MapCode, StoreProblem};

use crate::forms::refuse;
use fs_kernel_interfaces::module::kinds;

/// The refusal for a problem of the store.
#[must_use]
pub(crate) fn refusal_of(why: &StoreProblem) -> Refusal {
    match why {
        StoreProblem::NotFound => refuse(kinds::UNKNOWN_RECORD, "no such map"),
        StoreProblem::Conflict { current } => refuse(
            kinds::CONFLICT,
            format!("changed by someone else (revision {})", current.0),
        ),
        StoreProblem::TooLarge => refuse(kinds::REJECTED, "the map is bigger than a map may be"),
        StoreProblem::Damaged => refuse(kinds::INTERNAL, "the stored map cannot be read"),
        // A backend failure (its text goes to the log, never into a refusal) and anything a later version adds.
        _ => refuse(kinds::INTERNAL, "the store of the module failed"),
    }
}

/// The refusal for a no of the map (`Layer::check`, `add_layer` ...): its code word, nothing else.
#[must_use]
pub(crate) fn refusal_of_map(why: fs_map_module::Refusal) -> Refusal {
    let reason = why.code();
    let kind = match why.map_code() {
        MapCode::DuplicateLayer | MapCode::Unfit | MapCode::StateForbids | MapCode::FileDiffers => {
            kinds::CONFLICT
        }
        // A file that is not there and a file that is not yours are one answer: not found.
        MapCode::NoSuchLayer | MapCode::NoSuchFile => kinds::UNKNOWN_RECORD,
        MapCode::TooManyLayers | MapCode::TooManyTiles | MapCode::TooManyRegions => kinds::REJECTED,
        _ => kinds::BAD_ARGUMENTS,
    };
    refuse(kind, reason.as_str())
}
