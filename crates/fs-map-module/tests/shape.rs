//! The shape of the interface: the two traits are object-safe and thread-safe, the names check their form, and the plan counts
//! without a source.
//!
//! Pattern: Specification - each test is one promise of the interface.

use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_decision::{ReasonCode, Why};
use fs_kernel_types::ObjectId;
use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::{
    Cancelled, Downloading, Failed, Layer, LayerKind, MapCode, MapName, OfflineRegion, Planned,
    Ready, Refusal, RegionId, RegionState, SourceName, StyleName,
};
use fs_tiles::{RegionName, TileLimits, Zoom, ZoomRange};

fn thread_safe<T: ?Sized + Send + Sync>() {}

#[test]
fn the_traits_are_object_safe_and_thread_safe() {
    thread_safe::<dyn Layer>();
    thread_safe::<dyn RegionState>();
    let states: Vec<Box<dyn RegionState>> = vec![
        Box::new(Planned),
        Box::new(Cancelled),
        Box::new(Downloading::new(
            fs_tiles::TileCount::new(0),
            fs_tiles::ByteSize::new(0),
        )),
        Box::new(Failed::new(fs_tiles::TileCode::Policy)),
        Box::new(Ready::new(
            fs_kernel_types::FileRef {
                iri: <fs_kernel_types::Reference as fs_kernel_types::BasicValue>::parse(
                    "https://example.org/files/1",
                )
                .unwrap(),
                sha256: [0; 32],
                media_type: fs_kernel_types::MediaType("application/vnd.pmtiles".to_owned()),
            },
            fs_tiles::ByteSize::new(1),
        )),
    ];
    let names: Vec<String> = states.iter().map(|s| s.name().to_string()).collect();
    assert_eq!(names.len(), 5);
    assert!(names.iter().all(|n| n.starts_with("region.")));
}

#[test]
fn names_keep_their_form() {
    assert!(LayerKind::parse("layer.tiles").is_ok());
    assert!(SourceName::parse("Tiles").is_err());
    assert!(StyleName::parse("").is_err());
    assert!(MapName::new("My hiking map").is_ok());
    assert!(MapName::new("   ").is_err());
}

#[test]
fn every_refusal_is_a_reason_of_its_own() {
    for &code in MapCode::ALL {
        let reason = Refusal::new(code).code();
        assert_eq!(reason.as_str(), format!("map.{}", code.as_str()));
        assert_ne!(reason, ReasonCode::fixed("map.refused"));
    }
}

#[test]
fn a_plan_counts_without_any_source() {
    let limits = TileLimits::default();
    let zooms = ZoomRange::new(
        Zoom::new(3, &limits).unwrap(),
        Zoom::new(5, &limits).unwrap(),
    )
    .unwrap();
    let area = Bounds::new(
        Longitude::new(5.0).unwrap(),
        Latitude::new(47.0).unwrap(),
        Longitude::new(15.0).unwrap(),
        Latitude::new(55.0).unwrap(),
    )
    .unwrap();
    let region = OfflineRegion::new(
        RegionId::new(ObjectId([7; 16])),
        RegionName::new("Germany").unwrap(),
        area,
        zooms,
        SourceName::fixed("source.demo"),
    );
    let estimate = region.plan();
    assert_eq!(estimate.per_zoom().len(), 3);
}

#[test]
fn a_region_walks_planned_downloading_cancelled_and_a_cancel_is_not_a_delete() {
    use fs_kernel_decision::Ruling;
    let limits = TileLimits::default();
    let zooms = ZoomRange::new(
        Zoom::new(3, &limits).unwrap(),
        Zoom::new(4, &limits).unwrap(),
    )
    .unwrap();
    let area = Bounds::new(
        Longitude::new(5.0).unwrap(),
        Latitude::new(47.0).unwrap(),
        Longitude::new(15.0).unwrap(),
        Latitude::new(55.0).unwrap(),
    )
    .unwrap();
    let mut region = OfflineRegion::new(
        RegionId::new(ObjectId([7; 16])),
        RegionName::new("Walk").unwrap(),
        area,
        zooms,
        SourceName::fixed("source.demo"),
    );
    assert_eq!(region.state().name().to_string(), "region.planned");
    assert_eq!(region.start(), Ruling::Yes(()));
    assert_eq!(region.state().name().to_string(), "region.downloading");
    assert_eq!(region.cancel(), Ruling::Yes(()));
    assert_eq!(region.state().name().to_string(), "region.cancelled");
    assert_eq!(region.retry(), Ruling::Yes(()));
    assert_eq!(region.state().name().to_string(), "region.planned");
    assert_eq!(region.remove(), Ruling::Yes(()));
}
