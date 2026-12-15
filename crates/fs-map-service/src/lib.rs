//! `fs-map-service`: the module map as a service (one process per person) over fs-rpc. It serves the form source of the module `map`
//! as `Guarded<MapCore<M>>` (rights: the owner only): the forms `rows@1.0.0` (the list of the person's own maps) and
//! `single-record@1.2.0` (one map with its layers) and the commands `map.list`, `map.get`, `map.create`, `map.update`, `layer.add`,
//! `layer.remove` and `layer.move`. The maps are the port `Maps`, here `ObjectMaps` of `fs-map-store` over the object model.
//!
//! Nobody names the actor: the connection only decides who may call, the owner is the person "me" of the module person (the service
//! stays up and says `not-set-up-yet` until it exists). Who else may SEE a map is a sharing profile (`ProfileRef`, data); this crate
//! never evaluates it. First slice: nothing is deleted and nothing is taken back yet.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod args;
mod catalog;
mod catalog_file;
mod commands;
mod compose;
mod core;
mod describe;
mod errors;
mod forms;
mod limits;
mod region_args;
mod region_commands;
mod revision;
mod rows;
mod service;
mod start;

pub use catalog::{COMMANDS, FORMS};
pub use catalog_file::{read_type_catalog, type_catalog_bytes, type_registry};
pub use compose::{build, build_over};
pub use core::MapCore;
pub use describe::{
    MAP, MapType, OFFLINE_REGION, PLACES_LAYER, PlacesLayerType, RegionType, TILES_LAYER,
    TilesLayerType,
};
pub use forms::{
    COMMAND_CREATE, COMMAND_GET, COMMAND_LAYER_ADD, COMMAND_LAYER_MOVE, COMMAND_LAYER_REMOVE,
    COMMAND_LIST, COMMAND_REGION_CANCEL, COMMAND_REGION_CREATE, COMMAND_REGION_DOWNLOAD,
    COMMAND_REGION_FAILED, COMMAND_REGION_FINISHED, COMMAND_REGION_GET, COMMAND_REGION_LIST,
    COMMAND_REGION_PLAN, COMMAND_REGION_PROGRESS, COMMAND_REGION_REMOVE, COMMAND_REGION_RETRY,
    COMMAND_UPDATE, FORM_RECORD, FORM_ROWS, LEVEL, PROGRAM, PROVIDER,
};
pub use limits::{Limits, PageSize};
pub use service::MapService;
pub use start::MapModule;
