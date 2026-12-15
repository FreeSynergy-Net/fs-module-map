//! The ONE way the map module comes into being: from the start value of the shell.
//!
//! Pattern: Factory Method - the data folder, the owner (ready, never asked for here) and who on a connection is a person come from the
//! composition root; no owner, a data folder that is not private or a store that fails make no module.

use std::io;
use std::sync::Arc;

use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::{BasicValue as _, PersonRef};
use fs_map_module::{LayerKinds, Maps, NoFiles, Regions, StatByRef, StateKinds};
use fs_map_store::{ObjectMaps, ObjectRegions};
use fs_objects::{By, OpenOptions, TursoStore};
use fs_rpc::{Ports, Start, prepare_data_dir};

use crate::core::MapCore;
use crate::limits::Limits;
use crate::service::MapService;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-map-service";

/// The module over its store `objects.db` in [`Start::data`]. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made or opened then), the data folder is not private to this user or cannot be made, or
/// the store cannot be opened.
pub async fn build(start: &Start) -> io::Result<MapService<ObjectMaps<TursoStore>>> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let file = prepare_data_dir(start.data())?.join("objects.db");
    let store = TursoStore::open_with(&file, OpenOptions::default().with_owner(me.clone()))
        .await
        .map_err(io::Error::other)?;
    let by = By::new(me.id.canonical(), me.clone());
    // The limits are told to the store and to every map: one value, from the composition root.
    let limits = Limits::standard();
    let store = Arc::new(store);
    let maps = ObjectMaps::new(
        Arc::clone(&store),
        by.clone(),
        LayerKinds::standard(),
        limits.maps,
    );
    let regions = ObjectRegions::new(store, by, StateKinds::standard(), limits.regions.record());
    // The real adapter of the files store is a card: until it is wired in, no file is known, so no region can be finished.
    Ok(build_over(
        maps,
        Box::new(regions),
        Box::new(NoFiles),
        me,
        ports,
        limits,
    ))
}

/// The module over a store of maps (the object store, or the memory store of a test) behind the door, with the rules of `me`.
#[must_use]
pub fn build_over<M: Maps + 'static>(
    maps: M,
    regions: Box<dyn Regions>,
    files: Box<dyn StatByRef>,
    me: PersonRef,
    ports: Ports,
    limits: Limits,
) -> MapService<M> {
    let core = MapCore::new(
        maps,
        regions,
        files,
        me.clone(),
        LayerKinds::standard(),
        limits,
        Box::new(OwnerOnly::new(me)),
    );
    MapService::guarding(core, ports, |why| {
        eprintln!("{NAME}: connection dropped, the system did not say who it is: {why:?}");
    })
}
