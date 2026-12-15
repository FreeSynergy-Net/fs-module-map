//! The rows of the OWS Context import and export, hostile first.
//!
//! Pattern: Specification - each test is one promise of the import (K10) or of the export.

use fs_interfaces::object::ProfileRef;
use fs_kernel_types::GeoPoint;
use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::{MapName, SourceName, StartView, StyleName, TilesLayer, kit};
use fs_map_ows::{EnabledList, ImportContext, OwsCode, OwsLimits, SkipCode, export, import};
use fs_tiles::{TileLimits, Zoom};

fn name(word: &str) -> SourceName {
    SourceName::parse(word).unwrap()
}

fn context() -> ImportContext {
    ImportContext {
        sharing: ProfileRef::named("owner-only").unwrap(),
        style: StyleName::fixed("style.map.default"),
        view: StartView::new(
            GeoPoint::new(1.0, 2.0, None, None).unwrap(),
            Zoom::new(4, &TileLimits::default()).unwrap(),
        ),
    }
}

fn enabled() -> EnabledList {
    EnabledList::new(vec![name("osm.standard"), name("osm.topo")])
}

fn feature(id: &str, href: &str) -> String {
    format!(
        r#"{{"type":"Feature","id":"{id}","geometry":null,"properties":{{"title":"t","offerings":[{{"code":"c","operations":[{{"code":"GetTile","href":"{href}"}}]}}]}}}}"#
    )
}

fn file(extra_top: &str, features: &[String]) -> String {
    format!(
        r#"{{"type":"FeatureCollection","properties":{{"title":"Trip"}}{extra_top},"features":[{}]}}"#,
        features.join(",")
    )
}

fn refused(bytes: &[u8], limits: &OwsLimits) -> OwsCode {
    import(bytes, limits, &enabled(), &context())
        .unwrap_err()
        .code()
}

fn standard(text: &str) -> OwsCode {
    refused(text.as_bytes(), &OwsLimits::standard())
}

#[test]
fn a_good_file_becomes_a_map() {
    let text = file("", &[feature("a", "fs-source:osm.standard")]);
    let got = import(
        text.as_bytes(),
        &OwsLimits::standard(),
        &enabled(),
        &context(),
    )
    .unwrap();
    assert_eq!(got.map.name().as_str(), "Trip");
    assert_eq!(got.map.layers().len(), 1);
    assert_eq!(got.skipped.len(), 0);
}

#[test]
fn oversize_is_refused() {
    let text = file("", &[feature("a", "fs-source:osm.standard")]);
    assert_eq!(
        refused(text.as_bytes(), &OwsLimits::new(10, 10, 10)),
        OwsCode::Oversize
    );
}

#[test]
fn a_wider_limit_than_the_floor_is_clamped() {
    let wide = OwsLimits::new(usize::MAX, usize::MAX, usize::MAX);
    assert_eq!(wide, OwsLimits::standard());
    let big = vec![b' '; wide.bytes() + 1];
    assert_eq!(refused(&big, &wide), OwsCode::Oversize);
}

#[test]
fn too_deep_is_refused_before_parsing() {
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    assert_eq!(standard(&deep), OwsCode::TooDeep);
    // brackets inside strings do not count
    let quiet = file("", &[]).replace("Trip", "[[[[[[[[[[[[[[[[[[[[[[[[");
    assert!(
        import(
            quiet.as_bytes(),
            &OwsLimits::standard(),
            &enabled(),
            &context()
        )
        .is_ok()
    );
}

#[test]
fn too_many_layers_are_refused() {
    let many: Vec<String> = (0..3)
        .map(|n| feature(&format!("l{n}"), "fs-source:osm.standard"))
        .collect();
    let text = file("", &many);
    assert_eq!(
        refused(text.as_bytes(), &OwsLimits::new(1 << 20, 2, 16)),
        OwsCode::TooManyLayers
    );
}

#[test]
fn unknown_fields_are_refused_at_every_level() {
    assert_eq!(
        standard(&file(r#","surprise":1"#, &[])),
        OwsCode::UnknownField
    );
    let inner =
        feature("a", "fs-source:osm.standard").replace(r#""title":"t""#, r#""title":"t","evil":1"#);
    assert_eq!(standard(&file("", &[inner])), OwsCode::UnknownField);
}

#[test]
fn a_source_that_is_not_enabled_is_left_out_and_never_added() {
    let text = file(
        "",
        &[
            feature("a", "fs-source:osm.secret"),
            feature("b", "fs-source:osm.topo"),
        ],
    );
    let got = import(
        text.as_bytes(),
        &OwsLimits::standard(),
        &enabled(),
        &context(),
    )
    .unwrap();
    assert_eq!(got.map.layers().len(), 1);
    assert_eq!(got.skipped.len(), 1);
    assert_eq!(got.skipped[0].position, 0);
    assert_eq!(got.skipped[0].code, SkipCode::SourceNotEnabled);
}

#[test]
fn a_layer_naming_a_url_is_left_out_not_followed() {
    let text = file("", &[feature("a", "https://tiles.example/{z}/{x}/{y}.png")]);
    let got = import(
        text.as_bytes(),
        &OwsLimits::standard(),
        &enabled(),
        &context(),
    )
    .unwrap();
    assert!(got.map.layers().is_empty());
    assert_eq!(got.skipped[0].code, SkipCode::NoSourceName);
}

#[test]
fn duplicate_layer_names_and_sources_are_refused() {
    let one = feature("same", "fs-source:osm.standard");
    let two = feature("same", "fs-source:osm.topo");
    assert_eq!(
        standard(&file("", &[one.clone(), two])),
        OwsCode::DuplicateLayerName
    );
    let three = feature("other", "fs-source:osm.standard");
    assert_eq!(standard(&file("", &[one, three])), OwsCode::DuplicateSource);
}

#[test]
fn coordinates_must_be_wgs84() {
    assert_eq!(
        standard(&file(r#","bbox":[-200,0,10,10]"#, &[])),
        OwsCode::BadCoordinate
    );
    assert_eq!(
        standard(&file(r#","bbox":[0,0,10,95]"#, &[])),
        OwsCode::BadCoordinate
    );
    assert_eq!(
        standard(&file(r#","bbox":[0,20,10,10]"#, &[])),
        OwsCode::BadCoordinate
    );
    assert_eq!(
        standard(&file(r#","bbox":[0,0,10]"#, &[])),
        OwsCode::BadShape
    );
    // NaN and infinity are not JSON; a number out of range is refused by the parser
    assert_eq!(
        standard(&file(r#","bbox":[NaN,0,1,1]"#, &[])),
        OwsCode::BadJson
    );
    assert_eq!(
        standard(&file(r#","bbox":[0,0,1e999,1]"#, &[])),
        OwsCode::BadJson
    );
    let text = r#"{"type":"FeatureCollection","properties":{"title":"T","view":{"lat":91,"lon":0,"zoom":3}},"features":[]}"#;
    assert_eq!(standard(text), OwsCode::BadCoordinate);
}

#[test]
fn a_box_gives_the_centre_of_the_view() {
    let text = file(r#","bbox":[10,40,20,50]"#, &[]);
    let got = import(
        text.as_bytes(),
        &OwsLimits::standard(),
        &enabled(),
        &context(),
    )
    .unwrap();
    assert!((got.map.start().centre().lon() - 15.0).abs() < 1e-9);
    assert!((got.map.start().centre().lat() - 45.0).abs() < 1e-9);
}

#[test]
fn not_utf8_and_truncated_json_are_refused() {
    assert_eq!(
        refused(&[0x7b, 0xff, 0xfe, 0x7d], &OwsLimits::standard()),
        OwsCode::NotUtf8
    );
    let text = file("", &[feature("a", "fs-source:osm.standard")]);
    assert_eq!(standard(&text[..text.len() - 5]), OwsCode::BadJson);
    assert_eq!(standard(""), OwsCode::BadJson);
}

#[test]
fn a_refusal_carries_no_foreign_text() {
    let text = file(r#","SECRET-FIELD-NAME":1"#, &[]);
    let refusal = import(
        text.as_bytes(),
        &OwsLimits::standard(),
        &enabled(),
        &context(),
    )
    .unwrap_err();
    assert!(!format!("{refusal:?}").contains("SECRET"));
    assert_eq!(refusal.code().as_str(), "ows-unknown-field");
}

#[test]
fn the_export_writes_names_only_and_reads_back() {
    let mut map = kit::sample_map();
    let id = fs_map_module::LayerId::new(fs_kernel_types::ObjectId([7; 16]));
    assert!(matches!(
        map.add_layer(id, Box::new(TilesLayer::new(name("osm.standard")))),
        fs_kernel_decision::Ruling::Yes(())
    ));
    let out = export(&map);
    assert_eq!(out.left_out, 0);
    // the offering code is a standard identifier; no href is a URL
    assert!(
        !out.json.contains("\"href\":\"http"),
        "no URL is written: {}",
        out.json
    );
    assert!(
        !out.json.contains("owner-only"),
        "the sharing profile is not written"
    );
    let back = import(
        out.json.as_bytes(),
        &OwsLimits::standard(),
        &enabled(),
        &context(),
    )
    .unwrap();
    assert_eq!(back.map.name(), &MapName::new("Kit map").unwrap());
    assert_eq!(back.map.layers().len(), 1);
    assert!((back.map.start().centre().lat() - 52.5).abs() < 1e-9);
    assert_eq!(back.map.start().zoom().level(), 5);
    assert_eq!(back.skipped.len(), 0);
}
