//! The memory store meets the kit of the port `Maps`.
//!
//! Pattern: Conformance Kit caller.

use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference};
use fs_map_module::store_kit::run;
use fs_map_module::{LayerKinds, MapLimits, MemoryMaps};

fn person(last: char) -> PersonRef {
    PersonRef {
        id: Reference::parse(&format!(
            "urn:uuid:01900000-0000-7000-8000-00000000000{last}"
        ))
        .unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

#[tokio::test(flavor = "current_thread")]
async fn the_memory_store_meets_the_kit() {
    run(|limits: MapLimits| async move {
        let a = MemoryMaps::new(person('a'), LayerKinds::standard(), limits);
        let b = a.acting_for(person('b'));
        (a, b)
    })
    .await;
}
