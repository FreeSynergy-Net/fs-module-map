//! The memory store of regions meets the kit of the port `Regions`; every state has a reader.
//!
//! Pattern: Conformance Kit caller.

use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference};
use fs_map_module::region_kit::run;
use fs_map_module::{MemoryRegions, RecordLimit, StateKinds};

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
async fn the_memory_store_of_regions_meets_the_kit() {
    run(|record: RecordLimit| async move {
        let a = MemoryRegions::new(person('a'), StateKinds::standard(), record);
        let b = a.acting_for(person('b'));
        (a, b)
    })
    .await;
}

#[test]
fn an_unknown_state_has_no_reader() {
    use fs_kernel_types::contract_name::CheckedName;
    let record =
        fs_map_module::StateRecord::new(fs_map_module::StateName::parse("region.paused").unwrap());
    assert!(StateKinds::standard().from_as2(&record).is_err());
}
