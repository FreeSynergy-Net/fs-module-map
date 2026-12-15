//! The object store of regions meets the kit of the port `Regions`, and keeps a region as a plain AS2 object.
//!
//! Pattern: Conformance Kit caller + Specification.

use std::sync::Arc;

use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference};
use fs_map_module::kit::sample_region;
use fs_map_module::region_kit::run;
use fs_map_module::{RecordLimit, Regions, StateKinds};
use fs_map_store::ObjectRegions;
use fs_objects::testing::{options, owner};
use fs_objects::{By, Store, TursoStore};

fn other_person() -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-00000000000b").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

async fn handles(record: RecordLimit) -> (ObjectRegions<TursoStore>, ObjectRegions<TursoStore>) {
    let store = Arc::new(TursoStore::open_with(":memory:", options()).await.unwrap());
    let a = ObjectRegions::new(
        Arc::clone(&store),
        By::new("urn:fs:test-a", owner()),
        StateKinds::standard(),
        record,
    );
    let b = ObjectRegions::new(
        store,
        By::new("urn:fs:test-b", other_person()),
        StateKinds::standard(),
        record,
    );
    (a, b)
}

#[tokio::test(flavor = "current_thread")]
async fn the_object_store_of_regions_meets_the_kit() {
    run(handles).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_region_is_a_plain_as2_object_with_its_id() {
    let store = Arc::new(TursoStore::open_with(":memory:", options()).await.unwrap());
    let regions = ObjectRegions::new(
        Arc::clone(&store),
        By::new("urn:fs:test-a", owner()),
        StateKinds::standard(),
        RecordLimit::standard(),
    );
    let made = regions
        .create(sample_region("region.planned"))
        .await
        .unwrap();
    let raw = store
        .get(made.id.to_string().parse().unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(raw.envelope.object_type, "OfflineRegion");
    assert_eq!(raw.content["state"]["name"], "region.planned");
}
