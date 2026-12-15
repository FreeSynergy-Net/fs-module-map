//! The object store meets the kit of the port `Maps`, and keeps a map as a plain AS2 object with inline `MapLayer`s.
//!
//! Pattern: Conformance Kit caller + Specification.

use std::sync::Arc;

use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference};
use fs_map_module::store_kit::{map_with, run};
use fs_map_module::{LayerKinds, MapLimits, Maps};
use fs_map_store::ObjectMaps;
use fs_objects::testing::{options, owner};
use fs_objects::{By, Store, TursoStore};

fn other_person() -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-00000000000b").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

async fn handles(limits: MapLimits) -> (ObjectMaps<TursoStore>, ObjectMaps<TursoStore>) {
    let store = Arc::new(TursoStore::open_with(":memory:", options()).await.unwrap());
    let a = ObjectMaps::new(
        Arc::clone(&store),
        By::new("urn:fs:test-a", owner()),
        LayerKinds::standard(),
        limits,
    );
    let b = ObjectMaps::new(
        store,
        By::new("urn:fs:test-b", other_person()),
        LayerKinds::standard(),
        limits,
    );
    (a, b)
}

#[tokio::test(flavor = "current_thread")]
async fn the_object_store_meets_the_kit() {
    run(handles).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_map_is_a_plain_as2_object_with_inline_layers() {
    let store = Arc::new(TursoStore::open_with(":memory:", options()).await.unwrap());
    let maps = ObjectMaps::new(
        Arc::clone(&store),
        By::new("urn:fs:test-a", owner()),
        LayerKinds::standard(),
        MapLimits::standard(),
    );
    let made = maps.create(map_with("Hiking", 2)).await.unwrap();
    let raw = store
        .get(made.id.to_string().parse().unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(raw.envelope.object_type, "Map");
    assert_eq!(raw.envelope.name, "Hiking");
    let layers = raw.content["layers"].as_array().unwrap();
    assert_eq!(layers.len(), 2);
    assert!(layers.iter().all(|l| l["type"] == "MapLayer"));
}
