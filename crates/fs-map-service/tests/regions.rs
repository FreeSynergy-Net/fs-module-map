//! The region commands end to end: the wish, the order, what the host tells, and what nobody learns.
//!
//! Pattern: Scenario test - a real `Guarded<MapCore>` over the object store in memory, called over the socket like a frontend and
//! like the host on the person's own seat.
#![cfg(unix)]

mod common;

use common::{invoke, me, other, serve_as_stranger, serve_files, serve_with};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_map_module::region_kit::FakeFiles;
use fs_map_service::Limits;
use fs_rpc::{AllBots, OsUserIsPerson};
use tokio::task::LocalSet;

/// The area the scenarios use: a refusal must never contain these numbers.
const AREA: [(&str, &str); 6] = [
    ("area.west", "5.5"),
    ("area.south", "47.25"),
    ("area.east", "15.5"),
    ("area.north", "55.25"),
    ("zoom.min", "3"),
    ("zoom.max", "5"),
];
const SHA: &str = "0101010101010101010101010101010101010101010101010101010101010101";

fn create_args(name: &str) -> Vec<(&str, &str)> {
    let mut args = vec![("name", name), ("source", "source.osm")];
    args.extend(AREA);
    args
}

fn file_args<'a>(id: &'a str, sha: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("id", id),
        ("file.iri", "https://example.org/files/1"),
        ("file.sha256", sha),
        ("file.media-type", "application/vnd.pmtiles"),
        ("bytes", "4096"),
    ]
}

fn the_file() -> fs_kernel_types::FileRef {
    fs_map_module::file_ref_of(
        "https://example.org/files/1",
        SHA,
        "application/vnd.pmtiles",
    )
    .unwrap()
}

macro_rules! connected {
    ($s:ident, $files:expr, $body:block) => {{
        let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
        LocalSet::new()
            .run_until(async {
                let (socket, _stop) =
                    serve_files(dir.path(), me(), OsUserIsPerson, Limits::standard(), $files).await;
                let c = fs_rpc::connect::<form_source::Client>(&socket)
                    .await
                    .unwrap();
                let $s = &c.client;
                $body
            })
            .await;
    }};
}

#[tokio::test(flavor = "current_thread")]
async fn a_region_is_planned_counted_ordered_told_and_finished() {
    connected!(s, FakeFiles::default().holding(&the_file(), me()), {
        let plan = invoke(s, "region.plan", "", &AREA, "").await;
        assert!(
            !plan.failed && plan.text.starts_with("region-plan:"),
            "{plan:?}"
        );
        let made = invoke(s, "region.create", "", &create_args("Alps"), "").await;
        assert!(!made.failed, "{made:?}");
        let listed = invoke(s, "region.list", "", &[], "").await;
        assert_eq!(listed.text, "region-list:1");
        // a report before the order is refused: the host is told only while the region is downloading
        let early = invoke(
            s,
            "region.progress",
            &made.record,
            &[("tiles", "1"), ("bytes", "10")],
            "",
        )
        .await;
        assert!(
            early.failed && early.kind == "form-source-conflict",
            "{early:?}"
        );
        let started = invoke(s, "region.download", &made.record, &[], "1").await;
        assert!(!started.failed, "{started:?}");
        let progress = invoke(
            s,
            "region.progress",
            &made.record,
            &[("tiles", "1"), ("bytes", "10")],
            "",
        )
        .await;
        assert!(!progress.failed, "{progress:?}");
        let finished = invoke(
            s,
            "region.finished",
            &made.record,
            &file_args("", SHA)[1..],
            "",
        )
        .await;
        assert!(!finished.failed, "{finished:?}");
        let again = invoke(
            s,
            "region.finished",
            &made.record,
            &file_args("", SHA)[1..],
            "",
        )
        .await;
        assert!(
            !again.failed,
            "the same file again answers the same: {again:?}"
        );
        let removed = invoke(s, "region.remove", &made.record, &[], "5").await;
        assert!(!removed.failed, "{removed:?}");
        assert_eq!(
            invoke(s, "region.list", "", &[], "").await.text,
            "region-list:0"
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_file_that_is_not_there_or_not_yours_is_one_answer_and_the_state_does_not_move() {
    let theirs = FakeFiles::default().holding(&the_file(), other());
    connected!(s, theirs, {
        let made = invoke(s, "region.create", "", &create_args("Alps"), "").await;
        invoke(s, "region.download", &made.record, &[], "1").await;
        let not_yours = invoke(
            s,
            "region.finished",
            &made.record,
            &file_args("", SHA)[1..],
            "",
        )
        .await;
        let other_sha = "0202020202020202020202020202020202020202020202020202020202020202";
        let not_there = invoke(
            s,
            "region.finished",
            &made.record,
            &file_args("", other_sha)[1..],
            "",
        )
        .await;
        assert!(not_yours.failed && not_there.failed);
        assert_eq!(
            (&not_yours.kind, &not_yours.detail),
            (&not_there.kind, &not_there.detail)
        );
        assert_eq!(not_yours.kind, "form-source-unknown-record");
        let failed = invoke(
            s,
            "region.failed",
            &made.record,
            &[("code", "terms-forbid")],
            "",
        )
        .await;
        assert!(
            !failed.failed,
            "the region was still downloading: {failed:?}"
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_stale_revision_is_refused_and_a_cancel_can_be_retried() {
    connected!(s, FakeFiles::default(), {
        let made = invoke(s, "region.create", "", &create_args("Alps"), "").await;
        let ok = invoke(s, "region.download", &made.record, &[], "1").await;
        assert!(!ok.failed, "{ok:?}");
        let stale = invoke(s, "region.cancel", &made.record, &[], "1").await;
        assert!(
            stale.failed && stale.kind == "form-source-conflict",
            "{stale:?}"
        );
        let none = invoke(s, "region.cancel", &made.record, &[], "").await;
        assert!(none.failed, "{none:?}");
        let cancelled = invoke(s, "region.cancel", &made.record, &[], "2").await;
        assert!(!cancelled.failed, "{cancelled:?}");
        let retried = invoke(s, "region.retry", &made.record, &[], "3").await;
        assert!(!retried.failed, "{retried:?}");
        let running = invoke(s, "region.download", &made.record, &[], "4").await;
        assert!(!running.failed, "{running:?}");
        let cannot = invoke(s, "region.remove", &made.record, &[], "5").await;
        assert!(
            cannot.failed,
            "a running download is not removed: {cannot:?}"
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn refusals_carry_codes_and_never_the_area_and_unknown_ids_answer_alike() {
    connected!(s, FakeFiles::default(), {
        let made = invoke(s, "region.create", "", &create_args("Secret place"), "").await;
        let nowhere = "01900000-0000-7000-8000-0000000000ff";
        let unknown = invoke(s, "region.get", nowhere, &[], "").await;
        let told = invoke(
            s,
            "region.progress",
            nowhere,
            &[("tiles", "1"), ("bytes", "1")],
            "",
        )
        .await;
        let finished = invoke(s, "region.finished", nowhere, &file_args("", SHA)[1..], "").await;
        let failed = invoke(s, "region.failed", nowhere, &[("code", "io")], "").await;
        for r in [&unknown, &told, &finished, &failed] {
            assert!(r.failed && r.kind == "form-source-unknown-record", "{r:?}");
        }
        let stale = invoke(s, "region.download", &made.record, &[], "9").await;
        let over = invoke(
            s,
            "region.progress",
            &made.record,
            &[("tiles", "1"), ("bytes", "1")],
            "",
        )
        .await;
        for r in [&unknown, &stale, &over, &told] {
            let said = format!("{} {}", r.kind, r.detail);
            for secret in ["5.5", "47.25", "15.5", "55.25", "Secret place"] {
                assert!(!said.contains(secret), "a refusal named {secret}: {said}");
            }
        }
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_region_is_refused_and_the_limits_are_the_ones_told() {
    connected!(s, FakeFiles::default(), {
        let mut upside = create_args("A");
        upside.retain(|(k, _)| !k.starts_with("zoom"));
        upside.extend([("zoom.min", "6"), ("zoom.max", "3")]);
        assert!(invoke(s, "region.create", "", &upside, "").await.failed);
        assert!(
            invoke(s, "region.create", "", &[("name", "A")], "")
                .await
                .failed
        );
        assert!(
            invoke(s, "region.create", "", &create_args("  "), "")
                .await
                .failed
        );
        let unknown_code = invoke(
            s,
            "region.failed",
            "01900000-0000-7000-8000-0000000000ff",
            &[("code", "nonsense")],
            "",
        )
        .await;
        assert!(unknown_code.failed);
        assert_eq!(
            invoke(s, "region.list", "", &[], "").await.text,
            "region-list:0"
        );
    });
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let mut limits = Limits::standard();
    limits.regions.regions = fs_map_module::RegionLimit::new(1);
    limits.regions.tiles = fs_tiles::TileCount::new(1);
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve_with(dir.path(), me(), OsUserIsPerson, limits).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let big = invoke(&c.client, "region.create", "", &create_args("Big"), "").await;
            assert!(
                big.failed && big.detail.contains("too-many-tiles"),
                "{big:?}"
            );
        })
        .await;
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let mut limits = Limits::standard();
    limits.regions.regions = fs_map_module::RegionLimit::new(1);
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve_with(dir.path(), me(), OsUserIsPerson, limits).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            assert!(
                !invoke(&c.client, "region.create", "", &create_args("One"), "")
                    .await
                    .failed
            );
            let two = invoke(&c.client, "region.create", "", &create_args("Two"), "").await;
            assert!(
                two.failed && two.detail.contains("too-many-regions"),
                "{two:?}"
            );
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_and_another_person_are_refused_for_the_host_told_commands_too() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = common::serve(dir.path(), me(), AllBots).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            for (command, args) in [
                ("region.progress", vec![("tiles", "1"), ("bytes", "1")]),
                ("region.failed", vec![("code", "io")]),
                ("region.create", create_args("X")),
            ] {
                let r = invoke(
                    &c.client,
                    command,
                    "01900000-0000-7000-8000-0000000000ff",
                    &args,
                    "",
                )
                .await;
                assert!(
                    r.failed && r.kind == "form-source-forbidden",
                    "{command}: {r:?}"
                );
            }
        })
        .await;
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve_as_stranger(dir.path(), other()).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let r = invoke(
                &c.client,
                "region.failed",
                "01900000-0000-7000-8000-0000000000ff",
                &[("code", "io")],
                "",
            )
            .await;
            assert!(r.failed && r.kind == "form-source-forbidden", "{r:?}");
        })
        .await;
}
