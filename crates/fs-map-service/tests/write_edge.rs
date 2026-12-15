//! The write edge of the service: a bad coordinate or a swapped box on a command is refused with the typed refusal and nothing is stored.
//!
//! Pattern: Scenario test - a real `Guarded<MapCore>` over the object store in memory, called over the socket like a frontend; the
//! store is read back after each refusal (maps, layers, revision, regions).
#![cfg(unix)]

#[macro_use]
mod common;

use common::{CREATE, RECORD, ROWS, create_args, field, invoke, me, page_with, serve, serve_files};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_map_module::region_kit::FakeFiles;
use fs_map_service::Limits;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

const BAD_LAT: [&str; 5] = ["91", "-90.5", "abc", "NaN", "inf"];
const BAD_LON: [&str; 4] = ["181", "-180.1", "abc", "NaN"];

fn with<'a>(base: &[(&'a str, &'a str)], name: &str, value: &'a str) -> Vec<(&'a str, &'a str)> {
    let mut args: Vec<_> = base.iter().filter(|(k, _)| *k != name).copied().collect();
    args.push((Box::leak(name.to_owned().into_boxed_str()), value));
    args
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_start_point_is_refused_and_nothing_is_stored() {
    connected!(s, {
        for lat in BAD_LAT {
            let r = invoke(s, "map.create", "", &with(&CREATE, "lat", lat), "").await;
            assert!(
                r.failed && r.kind == "form-source-bad-arguments",
                "lat {lat}: {r:?}"
            );
        }
        for lon in BAD_LON {
            let r = invoke(s, "map.create", "", &with(&CREATE, "lon", lon), "").await;
            assert!(r.failed, "lon {lon}: {r:?}");
        }
        for empty in ["lat", "lon"] {
            let r = invoke(s, "map.create", "", &with(&CREATE, empty, ""), "").await;
            assert!(r.failed, "empty {empty}: {r:?}");
        }
        let none = page_with(s, ROWS, "all", "", 0).await.unwrap();
        assert_eq!(none.total, Some(0), "nothing stored by a refused create");

        let made = invoke(s, "map.create", "", &CREATE, "").await;
        assert!(!made.failed, "{made:?}");
        let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        let revision = open.rows[0].3.clone();
        for (name, value) in [
            ("lat", "91"),
            ("lat", "abc"),
            ("lat", ""),
            ("lon", "181"),
            ("lon", "NaN"),
        ] {
            let r = invoke(s, "map.update", &made.record, &[(name, value)], &revision).await;
            assert!(r.failed, "update {name} {value}: {r:?}");
        }
        let after = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(after.rows[0].3, revision, "the revision did not move");
        assert_eq!(field(&after.rows[0], "lat"), "52.5");
        assert_eq!(field(&after.rows[0], "lon"), "13.4");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_places_box_is_refused_and_no_layer_is_stored() {
    connected!(s, {
        let made = invoke(s, "map.create", "", &CREATE, "").await;
        let cases: [(&str, [&str; 4]); 8] = [
            ("lat 91", ["5", "47", "15", "91"]),
            ("lat abc", ["5", "abc", "15", "55"]),
            ("empty lat", ["5", "47", "15", ""]),
            ("empty lon", ["", "47", "15", "55"]),
            ("swapped", ["5", "55", "15", "47"]),
            ("lon 181", ["181", "47", "15", "55"]),
            ("nan", ["5", "NaN", "15", "55"]),
            ("line", ["5", "47", "5", "55"]),
        ];
        let mut revision = "1".to_owned();
        for (what, [w, so, e, n]) in cases {
            let r = invoke(
                s,
                "layer.add",
                &made.record,
                &[
                    ("kind", "layer.places"),
                    ("area.west", w),
                    ("area.south", so),
                    ("area.east", e),
                    ("area.north", n),
                ],
                &revision,
            )
            .await;
            assert!(r.failed, "{what}: {r:?}");
            let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
            assert_eq!(open.rows[0].3, "1", "{what}: the revision did not move");
            assert!(
                !open.rows[0].2.iter().any(|(p, _)| p == "layer"),
                "{what}: a layer was stored"
            );
            revision.clone_from(&open.rows[0].3);
        }
        let crossing = invoke(
            s,
            "layer.add",
            &made.record,
            &[
                ("kind", "layer.places"),
                ("area.west", "170"),
                ("area.south", "47"),
                ("area.east", "-170"),
                ("area.north", "55"),
            ],
            &revision,
        )
        .await;
        assert!(
            !crossing.failed,
            "an antimeridian box is valid: {crossing:?}"
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_region_area_is_refused_and_no_region_is_stored() {
    connected_files!(s, FakeFiles::default(), {
        let cases = [
            ("area.south", "91"),
            ("area.north", "abc"),
            ("area.west", ""),
            ("area.east", "181"),
            ("area.west", "NaN"),
        ];
        for (name, value) in cases {
            let r = invoke(
                s,
                "region.create",
                "",
                &with(&create_args("A"), name, value),
                "",
            )
            .await;
            assert!(
                r.failed && r.kind == "form-source-bad-arguments",
                "{name} {value}: {r:?}"
            );
        }
        let mut swapped = with(&create_args("A"), "area.south", "56");
        swapped = with(&swapped, "area.north", "47");
        let r = invoke(s, "region.create", "", &swapped, "").await;
        assert!(r.failed, "{r:?}");
        assert_eq!(
            invoke(s, "region.list", "", &[], "").await.text,
            "region-list:0"
        );
        let ok = with(
            &with(&create_args("A"), "area.west", "170"),
            "area.east",
            "-170",
        );
        let r = invoke(s, "region.create", "", &ok, "").await;
        assert!(!r.failed, "an antimeridian region is valid: {r:?}");
    });
}
