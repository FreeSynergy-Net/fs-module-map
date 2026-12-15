//! The write edge of the places layer: a record with a bad coordinate or a swapped box is never turned into a layer.
//!
//! Pattern: Specification - each test is one promise of the reader that every write (command or store) passes through.

use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::{FieldName, FieldValue, LayerKind, LayerKinds, LayerRecord, MapCode};

const EDGES: [&str; 4] = ["area.west", "area.south", "area.east", "area.north"];

fn record(values: [&str; 4]) -> LayerRecord {
    let mut record = LayerRecord::new(LayerKind::parse("layer.places").unwrap());
    for (name, value) in EDGES.iter().zip(values) {
        record = record.with(
            FieldName::parse(name).unwrap(),
            FieldValue::Text(value.to_owned()),
        );
    }
    record
}

fn refused(values: [&str; 4]) -> bool {
    match LayerKinds::standard().from_as2(&record(values)) {
        Err(refusal) => {
            assert_eq!(refusal.map_code(), MapCode::BadRecord);
            true
        }
        Ok(_) => false,
    }
}

#[test]
fn a_latitude_outside_the_earth_is_refused() {
    assert!(refused(["5", "91", "15", "92"]), "south 91");
    assert!(refused(["5", "47", "15", "91"]), "north 91");
    assert!(refused(["5", "-91", "15", "55"]), "south -91");
}

#[test]
fn a_longitude_outside_the_earth_is_refused() {
    assert!(refused(["181", "47", "15", "55"]), "west 181");
    assert!(refused(["5", "47", "-181", "55"]), "east -181");
}

#[test]
fn a_coordinate_that_is_no_number_is_refused() {
    assert!(refused(["5", "abc", "15", "55"]));
    assert!(refused(["5", "47", "15", ""]));
    assert!(refused(["", "47", "15", "55"]));
    assert!(refused(["5", "NaN", "15", "55"]));
    assert!(refused(["5", "47", "inf", "55"]));
}

#[test]
fn a_swapped_box_is_refused_but_an_antimeridian_box_is_not() {
    assert!(refused(["5", "55", "15", "47"]), "south north of north");
    assert!(
        !refused(["170", "47", "-170", "55"]),
        "west east of east crosses the antimeridian and is valid"
    );
}
