//! `fs-map-store`: the saved maps of the module map on the object model. Its ONE responsibility: the port `Maps` over `fs-objects`,
//! so a map is an AS2 object of the type `Map` whose ordered layers are inline `MapLayer` objects, and every change is one unit
//! with its entry in the log.
//!
//! The revision of a map is the `rev` of its object (the port's `Revision` is the revision type of the object model, no second one);
//! a stale replace is the `Conflict` of the store's compare-and-set. A store acts for ONE person: it lists and opens only the objects
//! that person owns, and another person's map answers like an unknown id. There is no delete here (it comes as the AS2 `Delete` of
//! the log with the trash). `OfflineRegion` is not stored here (MP-3).
//!
//! Not here: the rules of a map and its layers (`fs-map-module`), the wire and the forms (`fs-map-service`).
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod object_maps;
mod object_regions;

pub use object_maps::ObjectMaps;
pub use object_regions::ObjectRegions;
