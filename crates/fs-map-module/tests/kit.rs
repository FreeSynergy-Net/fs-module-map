//! Every kind of layer of this crate passes the kit.
//!
//! Pattern: Conformance Kit caller - the kit runs on the samples of each standard kind.

use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_types::contract_name::{CheckedName, KindName};
use fs_map_module::{Layer, LayerKinds, PlacesLayer, PlacesQuery, SourceName, TilesLayer, kit};

fn samples() -> Vec<Box<dyn Layer>> {
    let area = Bounds::new(
        Longitude::new(5.0).unwrap(),
        Latitude::new(47.0).unwrap(),
        Longitude::new(15.0).unwrap(),
        Latitude::new(55.0).unwrap(),
    )
    .unwrap();
    vec![
        Box::new(TilesLayer::new(SourceName::parse("source.demo").unwrap())),
        Box::new(PlacesLayer::new(PlacesQuery::new(
            Some(KindName::parse("Place").unwrap()),
            None,
            area,
        ))),
    ]
}

#[test]
fn the_standard_kinds_pass_the_kit() {
    kit::run(&LayerKinds::standard(), &samples);
}

#[test]
fn the_states_of_a_region_meet_the_table() {
    kit::run_states();
}
