//! The rows every kind of layer must pass.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row for the kinds it is given; the rows say what a
//! `Layer` promises and nothing about one kind. A crate that adds a kind (`GeoJSON`, WFS ...) runs them on its own samples.
//! Behind the feature `conformance`.

use fs_interfaces::object::ProfileRef;
use fs_kernel_decision::Ruling;
use fs_kernel_types::GeoPoint;
use fs_tiles::TileLimits;
use fs_tiles::Zoom;

use crate::{
    Layer, LayerId, LayerKinds, LayerLimit, LayerRecord, Map, MapCode, MapName, Refusal, StartView,
    StyleName,
};

/// A fresh map for the rows.
///
/// # Panics
/// Never for the fixed values used here.
#[must_use]
pub fn sample_map() -> Map {
    let start = StartView::new(
        GeoPoint::new(52.5, 13.4, None, None).expect("a point"),
        Zoom::new(5, &TileLimits::default()).expect("a zoom"),
    );
    Map::new(
        MapName::new("Kit map").expect("a name"),
        start,
        StyleName::fixed("style.map.default"),
        ProfileRef::named("owner-only").expect("a profile"),
    )
}

fn id(n: u8) -> LayerId {
    LayerId::new(fs_kernel_types::ObjectId([n; 16]))
}

pub(crate) fn code(verdict: &Ruling<(), Refusal>) -> Option<MapCode> {
    match verdict {
        Ruling::No(refusal) => Some(refusal.map_code()),
        _ => None,
    }
}

/// Runs every row for the kinds of `samples`. `samples` gives, on each call, a fresh list of layers whose members are
/// different kinds or contents; two calls give equal contents (the rows use the second list as the duplicates).
///
/// # Panics
/// A row that a kind does not meet.
pub fn run(kinds: &LayerKinds, samples: &dyn Fn() -> Vec<Box<dyn Layer>>) {
    accepted_then_refused_as_duplicate(samples);
    round_trip(kinds, samples);
    unknown_kind_is_refused(kinds);
    hostile_rows(samples);
}

fn accepted_then_refused_as_duplicate(samples: &dyn Fn() -> Vec<Box<dyn Layer>>) {
    let mut map = sample_map();
    for (n, layer) in (1u8..).zip(samples()) {
        assert_eq!(
            map.add_layer(id(n), layer),
            Ruling::Yes(()),
            "a layer of a fresh map is accepted"
        );
    }
    let held = map.layers().len();
    for (n, layer) in (100u8..).zip(samples()) {
        assert_eq!(
            code(&map.add_layer(id(n), layer)),
            Some(MapCode::DuplicateLayer),
            "the same content twice is refused"
        );
    }
    assert_eq!(map.layers().len(), held, "a refused layer is not kept");
}

fn round_trip(kinds: &LayerKinds, samples: &dyn Fn() -> Vec<Box<dyn Layer>>) {
    for layer in samples() {
        let record = layer.to_as2();
        assert_eq!(
            *record.kind(),
            layer.kind(),
            "the record carries the kind of the layer"
        );
        let back = kinds
            .from_as2(&record)
            .expect("a written record reads back");
        assert_eq!(
            back.to_as2(),
            record,
            "write, read, write gives the same record"
        );
        assert_eq!(back.kind(), layer.kind());
    }
}

fn unknown_kind_is_refused(kinds: &LayerKinds) {
    let record = LayerRecord::new(crate::LayerKind::fixed("layer.no-such-kind"));
    let refused = kinds.from_as2(&record).err().map(Refusal::map_code);
    assert_eq!(
        refused,
        Some(MapCode::UnknownKind),
        "an unknown kind is a refusal, never a panic"
    );
}

fn hostile_rows(samples: &dyn Fn() -> Vec<Box<dyn Layer>>) {
    // An empty or blank name never becomes a map name.
    assert!(MapName::new("").is_err());
    assert!(MapName::new("  \t ").is_err());
    // The same id twice is refused, even for a different layer.
    let mut map = sample_map();
    let mut layers = samples();
    let first = layers.remove(0);
    assert_eq!(map.add_layer(id(1), first), Ruling::Yes(()));
    if let Some(other) = layers.pop() {
        assert_eq!(
            code(&map.add_layer(id(1), other)),
            Some(MapCode::DuplicateLayer)
        );
    }
    // A map with a cap of one layer refuses the next one.
    let mut capped = sample_map().with_limit(LayerLimit::new(1));
    let mut layers = samples();
    assert_eq!(capped.add_layer(id(1), layers.remove(0)), Ruling::Yes(()));
    if let Some(next) = layers.pop() {
        assert_eq!(
            code(&capped.add_layer(id(2), next)),
            Some(MapCode::TooManyLayers)
        );
    }
    // Removing or moving what is not there is a refusal, not a panic.
    assert_eq!(code(&map.remove_layer(id(77))), Some(MapCode::NoSuchLayer));
    assert_eq!(code(&map.move_layer(id(77), 0)), Some(MapCode::NoSuchLayer));
    assert_eq!(code(&map.move_layer(id(1), 99)), Some(MapCode::BadPosition));
}

pub use crate::region_sample::sample_region;
pub use crate::state_kit::run_states;
