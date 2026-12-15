//! The region commands at their limits: a bad region is refused, and the host-told commands are closed to bots and strangers.
//!
//! Pattern: Scenario test - a real `Guarded<MapCore>` over the object store in memory, called over the socket like a frontend and
//! like the host on the person's own seat.
#![cfg(unix)]

#[macro_use]
mod common;

use common::{create_args, invoke, me, other, serve_as_stranger, serve_files, serve_with};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_map_module::region_kit::FakeFiles;
use fs_map_service::Limits;
use fs_rpc::{AllBots, OsUserIsPerson};
use tokio::task::LocalSet;

#[tokio::test(flavor = "current_thread")]
async fn a_bad_region_is_refused_and_the_limits_are_the_ones_told() {
    connected_files!(s, FakeFiles::default(), {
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
