//! `fs-map-ows`: import and export of OWS Context (OGC 14-055, `GeoJSON` encoding) for a saved `Map` with its tiles layers.
//!
//! The import reads UNTRUSTED foreign JSON. It never fetches anything, never adds a source to the host's list (a source in
//! the file is only a NAME the person must enable) and refuses with codes only, never with foreign text. The export writes
//! names only: no URL, no key, no sharing profile.
//!
//! Pattern: Facade - this file only declares modules and re-exports.
#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod code;
mod enabled;
mod export;
mod fields;
mod layers;
mod limits;
mod read;
mod scan;
mod source;

pub use code::{OwsCode, OwsRefusal, SkipCode, Skipped};
pub use enabled::{EnabledList, EnabledSources};
pub use export::{Exported, export};
pub use limits::OwsLimits;
pub use read::{ImportContext, Imported, import};
