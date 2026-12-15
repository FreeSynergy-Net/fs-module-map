//! The packed catalog of the module: its commands and the forms it offers.
//!
//! Pattern: Registry (data, not code) - the ONE place is `catalog/` of the repository, the folder the module package ships; no copy and no
//! link in the crate. Texts are in `texts/` next to it.

/// The commands of the module, as `catalog/commands.json` declares them.
pub const COMMANDS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/commands.json"
));
/// The forms of the module, as `catalog/forms.json` declares them.
pub const FORMS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/forms.json"
));
