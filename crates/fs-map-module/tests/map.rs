//! The rules of a map that the kit does not say for every kind: a query without extent, the order of layers, the default cap.
//!
//! Pattern: Specification - each test is one promise of `Map`.

use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_decision::Ruling;
use fs_kernel_types::ObjectId;
use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::{
    LayerId, LayerLimit, MapCode, PlacesLayer, PlacesQuery, SourceName, TilesLayer, kit,
};

fn id(n: u8) -> LayerId {
    LayerId::new(ObjectId([n; 16]))
}

fn tiles(name: &str) -> Box<dyn fs_map_module::Layer> {
    Box::new(TilesLayer::new(SourceName::parse(name).unwrap()))
}

#[test]
fn a_query_without_extent_is_refused() {
    let line = Bounds::new(
        Longitude::new(5.0).unwrap(),
        Latitude::new(47.0).unwrap(),
        Longitude::new(5.0).unwrap(),
        Latitude::new(55.0).unwrap(),
    )
    .unwrap();
    let mut map = kit::sample_map();
    let verdict = map.add_layer(
        id(1),
        Box::new(PlacesLayer::new(PlacesQuery::new(None, None, line))),
    );
    match verdict {
        Ruling::No(refusal) => assert_eq!(refusal.map_code(), MapCode::BadQuery),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn layers_move_and_leave() {
    let mut map = kit::sample_map();
    for (n, name) in [(1, "source.a"), (2, "source.b"), (3, "source.c")] {
        assert_eq!(map.add_layer(id(n), tiles(name)), Ruling::Yes(()));
    }
    assert_eq!(map.move_layer(id(3), 0), Ruling::Yes(()));
    assert_eq!(map.layers()[0].id(), id(3));
    assert_eq!(map.remove_layer(id(1)), Ruling::Yes(()));
    assert_eq!(map.layers().len(), 2);
}

#[test]
fn the_default_cap_is_ten_thousand() {
    let limit = LayerLimit::standard();
    assert!(limit.allows_one_more(9_999));
    assert!(!limit.allows_one_more(10_000));
}
