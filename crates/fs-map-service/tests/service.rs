//! The map service end to end: create, list, open, change with the revision, layers, a stale change, a bot and another person at the
//! door, and what a refusal never says.
//!
//! Pattern: Scenario test - a real `Guarded<MapCore>` over the object store in memory, called over the socket like a frontend.
#![cfg(unix)]

#[macro_use]
mod common;

use common::{CREATE, RECORD, ROWS, field, invoke, me, page_with, serve, serve_with};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_map_module::{LayerLimit, MapLimits};
use fs_map_service::Limits;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

#[tokio::test(flavor = "current_thread")]
async fn a_map_is_made_listed_opened_and_changed_with_its_revision() {
    connected!(s, {
        let made = invoke(s, "map.create", "", &CREATE, "").await;
        assert!(!made.failed, "{made:?}");
        assert_eq!(made.text, "map-created");

        let list = page_with(s, ROWS, "all", "", 0).await.unwrap();
        assert_eq!(list.total, Some(1));
        assert_eq!(list.may, ["map.create"]);
        let row = &list.rows[0];
        assert_eq!(row.0, made.record);
        assert_eq!(field(row, "name"), "Hiking");
        assert_eq!(field(row, "style"), "style.map.default");
        assert_eq!(field(row, "layers"), "0");
        assert_eq!(row.3, "1");

        let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&open.rows[0], "sharing"), "owner-only");
        assert_eq!(field(&open.rows[0], "lat"), "52.5");

        let changed = invoke(
            s,
            "map.update",
            &made.record,
            &[("name", "Alps"), ("zoom", "7")],
            &open.rows[0].3,
        )
        .await;
        assert!(!changed.failed, "{changed:?}");
        let again = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&again.rows[0], "name"), "Alps");
        assert_eq!(field(&again.rows[0], "zoom"), "7");
        assert_eq!(
            field(&again.rows[0], "lat"),
            "52.5",
            "what was not named stays"
        );
        assert_eq!(again.rows[0].3, "2");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn layers_are_added_moved_and_removed_and_a_repeat_is_refused() {
    connected!(s, {
        let made = invoke(s, "map.create", "", &CREATE, "").await;
        let one = invoke(
            s,
            "layer.add",
            &made.record,
            &[("kind", "layer.tiles"), ("source", "source.osm")],
            "1",
        )
        .await;
        assert!(!one.failed, "{one:?}");
        let again = invoke(
            s,
            "layer.add",
            &made.record,
            &[("kind", "layer.tiles"), ("source", "source.osm")],
            "2",
        )
        .await;
        assert!(
            again.failed && again.kind == "form-source-conflict",
            "{again:?}"
        );
        let two = invoke(
            s,
            "layer.add",
            &made.record,
            &[
                ("kind", "layer.places"),
                ("area.west", "5"),
                ("area.south", "47"),
                ("area.east", "15"),
                ("area.north", "55"),
            ],
            "2",
        )
        .await;
        assert!(!two.failed, "{two:?}");
        let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        let layers: Vec<&str> = open.rows[0]
            .2
            .iter()
            .filter(|(p, _)| p == "layer")
            .map(|(_, t)| t.as_str())
            .collect();
        assert_eq!(layers.len(), 2);
        let first = layers[0].split(' ').next().unwrap().to_owned();
        let moved = invoke(
            s,
            "layer.move",
            &made.record,
            &[("layer", &first), ("position", "1")],
            "3",
        )
        .await;
        assert!(!moved.failed, "{moved:?}");
        let removed = invoke(s, "layer.remove", &made.record, &[("layer", &first)], "4").await;
        assert!(!removed.failed, "{removed:?}");
        let last = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(
            last.rows[0].2.iter().filter(|(p, _)| p == "layer").count(),
            1
        );
        let unknown = invoke(s, "layer.remove", &made.record, &[("layer", &first)], "5").await;
        assert!(unknown.failed, "{unknown:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_stale_change_is_a_conflict_and_a_missing_revision_is_refused() {
    connected!(s, {
        let made = invoke(s, "map.create", "", &CREATE, "").await;
        let ok = invoke(s, "map.update", &made.record, &[("name", "x")], "1").await;
        assert!(!ok.failed, "{ok:?}");
        let stale = invoke(s, "map.update", &made.record, &[("name", "y")], "1").await;
        assert!(stale.failed);
        assert_eq!(stale.kind, "form-source-conflict");
        let none = invoke(s, "map.update", &made.record, &[("name", "z")], "").await;
        assert!(none.failed, "{none:?}");
        let page = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&page.rows[0], "name"), "x");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_map_is_refused_and_nothing_is_made() {
    connected!(s, {
        let empty = invoke(
            s,
            "map.create",
            "",
            &[("name", "  "), ("lat", "1"), ("lon", "1"), ("zoom", "1")],
            "",
        )
        .await;
        assert!(empty.failed, "{empty:?}");
        let off = invoke(
            s,
            "map.create",
            "",
            &[("name", "A"), ("lat", "91"), ("lon", "1"), ("zoom", "1")],
            "",
        )
        .await;
        assert!(off.failed, "{off:?}");
        let no_view = invoke(s, "map.create", "", &[("name", "A")], "").await;
        assert!(no_view.failed, "{no_view:?}");
        assert_eq!(
            page_with(s, ROWS, "all", "", 0).await.unwrap().total,
            Some(0)
        );
        let made = invoke(s, "map.create", "", &CREATE, "").await;
        let odd = invoke(
            s,
            "layer.add",
            &made.record,
            &[("kind", "layer.no-such")],
            "1",
        )
        .await;
        assert!(odd.failed, "{odd:?}");
        let empty_area = invoke(
            s,
            "layer.add",
            &made.record,
            &[
                ("kind", "layer.places"),
                ("area.west", "5"),
                ("area.south", "47"),
                ("area.east", "5"),
                ("area.north", "55"),
            ],
            "1",
        )
        .await;
        assert!(empty_area.failed, "{empty_area:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn the_layer_cap_is_the_one_the_service_was_told() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let limits = Limits {
        maps: MapLimits {
            layers: LayerLimit::new(1),
            ..MapLimits::standard()
        },
        ..Limits::standard()
    };
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve_with(dir.path(), me(), OsUserIsPerson, limits).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let s = &c.client;
            let made = invoke(s, "map.create", "", &CREATE, "").await;
            let one = invoke(
                s,
                "layer.add",
                &made.record,
                &[("kind", "layer.tiles"), ("source", "source.a")],
                "1",
            )
            .await;
            assert!(!one.failed, "{one:?}");
            let two = invoke(
                s,
                "layer.add",
                &made.record,
                &[("kind", "layer.tiles"), ("source", "source.b")],
                "2",
            )
            .await;
            assert!(
                two.failed && two.detail.contains("too-many-layers"),
                "{two:?}"
            );
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_list_is_paged_by_the_cursor() {
    connected!(s, {
        for n in ["a", "b", "c"] {
            invoke(
                s,
                "map.create",
                "",
                &[("name", n), ("lat", "1"), ("lon", "1"), ("zoom", "1")],
                "",
            )
            .await;
        }
        let first = page_with(s, ROWS, "all", "", 2).await.unwrap();
        assert_eq!(first.rows.len(), 2);
        assert_eq!(first.next, "2");
        let second = page_with(s, ROWS, "all", &first.next, 2).await.unwrap();
        assert_eq!(second.rows.len(), 1);
        assert_eq!(second.next, "");
        let count = invoke(s, "map.list", "", &[("limit", "2")], "").await;
        assert_eq!(
            (count.text.as_str(), count.record.as_str()),
            ("map-list:2:more", "2")
        );
    });
}
