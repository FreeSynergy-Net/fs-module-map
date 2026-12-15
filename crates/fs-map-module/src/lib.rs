//! `fs-map-module`: what the module `map` knows about what a person has decided about looking at a map: the saved `Map`
//! (a start view, ordered layers, a style by name, who may see it) and the `OfflineRegion` (the wish for an offline package
//! and its state). It holds no place, no tile byte, no source and no drawing; it never fetches anything.
//!
//! Interface commit (slice MP-1a): the names, the traits and the records; the bodies that carry a rule are `todo!()` until the
//! traits are reviewed.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// interface commit, bodies follow in MP-1b
#![allow(clippy::todo, reason = "interface commit, bodies follow in MP-1b")]

pub mod content;
mod estimate;
mod fields;
#[cfg(feature = "conformance")]
pub mod kit;
mod layer;
mod layer_kinds;
mod layer_ref;
mod limit;
mod map;
mod map_name;
mod memory;
mod memory_regions;
mod name_form;
mod names;
mod offline_region;
mod places_layer;
mod problem_store;
mod progress;
mod refusal;
pub mod region_content;
#[cfg(feature = "conformance")]
pub mod region_kit;
#[cfg(feature = "conformance")]
mod region_sample;
mod region_state;
mod region_store;
mod repeated;
mod start_view;
mod stat_by_ref;
mod state_kinds;
#[cfg(feature = "conformance")]
mod state_kit;
mod state_record;
mod states;
mod states_end;
mod store;
#[cfg(feature = "conformance")]
pub mod store_kit;
mod tiles_layer;

pub use estimate::Estimate;
pub use fields::{FieldName, FieldValue, LayerRecord};
pub use layer::Layer;
pub use layer_kinds::{LayerKinds, LayerReader};
pub use layer_ref::{LayerRef, Visibility};
pub use limit::{LayerLimit, MapLimits, RecordLimit, RegionLimit, RegionLimits};
pub use map::Map;
pub use map_name::{MAP_NAME_MAX, MapName};
pub use names::{LayerId, LayerKind, MapId, RegionId, StateName, StyleName};
// SourceName moves to fs-tiles (card): then this line becomes `pub use fs_tiles::SourceName;` and nothing else changes.
pub use memory::MemoryMaps;
pub use memory_regions::MemoryRegions;
pub use names::SourceName;
pub use offline_region::OfflineRegion;
pub use places_layer::{PlacesLayer, PlacesLayerReader, PlacesQuery};
pub use problem_store::StoreProblem;
pub use progress::Progress;
pub use refusal::{MapCode, Refusal, Verdict};
pub use region_state::{Next, RegionState};
pub use region_store::{RegionPage, Regions, StoredRegion};
pub use start_view::StartView;
pub use stat_by_ref::{FileStat, NoFiles, StatByRef};
pub use state_kinds::{StateKinds, StateReader, file_ref_of, tile_code_named};
pub use state_record::StateRecord;
pub use states::{Downloading, Planned, Ready};
pub use states_end::{Cancelled, Failed};
pub use store::{MapPage, Maps, PageRequest, StoredMap};
pub use tiles_layer::{TilesLayer, TilesLayerReader};
