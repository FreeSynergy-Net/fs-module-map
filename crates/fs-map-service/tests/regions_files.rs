//! `region.finished` and the size of the kept file: a size the files store knows must be the size the host reported.
//!
//! Pattern: Scenario test - a real `Guarded<MapCore>` over the object store in memory, called over the socket like the host on the
//! person's own seat.
#![cfg(unix)]

#[macro_use]
mod common;

use common::{SHA, create_args, file_args, invoke, me, serve_files, the_file};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_map_module::region_kit::FakeFiles;
use fs_map_service::Limits;
use fs_rpc::OsUserIsPerson;
use fs_tiles::ByteSize;
use tokio::task::LocalSet;

#[tokio::test(flavor = "current_thread")]
async fn a_known_size_that_equals_the_report_finishes() {
    let files = FakeFiles::default().holding_sized(&the_file(), me(), ByteSize::new(4096));
    connected_files!(s, files, {
        let made = invoke(s, "region.create", "", &create_args("Alps"), "").await;
        invoke(s, "region.download", &made.record, &[], "1").await;
        let done = invoke(
            s,
            "region.finished",
            &made.record,
            &file_args("", SHA)[1..],
            "",
        )
        .await;
        assert!(!done.failed, "{done:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_known_size_that_differs_is_file_differs_and_nothing_changes() {
    let files = FakeFiles::default().holding_sized(&the_file(), me(), ByteSize::new(1));
    connected_files!(s, files, {
        let made = invoke(s, "region.create", "", &create_args("Alps"), "").await;
        invoke(s, "region.download", &made.record, &[], "1").await;
        let done = invoke(
            s,
            "region.finished",
            &made.record,
            &file_args("", SHA)[1..],
            "",
        )
        .await;
        assert!(
            done.failed && done.detail.contains("file-differs"),
            "{done:?}"
        );
        let again = invoke(s, "region.get", &made.record, &[], "").await;
        assert!(!again.failed, "{again:?}");
        // still downloading: a correct report is still taken after the wrong one
        let progress = invoke(
            s,
            "region.progress",
            &made.record,
            &[("tiles", "1"), ("bytes", "10")],
            "",
        )
        .await;
        assert!(!progress.failed, "the region did not move: {progress:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn an_unknown_size_is_accepted() {
    let files = FakeFiles::default().holding(&the_file(), me());
    connected_files!(s, files, {
        let made = invoke(s, "region.create", "", &create_args("Alps"), "").await;
        invoke(s, "region.download", &made.record, &[], "1").await;
        let done = invoke(
            s,
            "region.finished",
            &made.record,
            &file_args("", SHA)[1..],
            "",
        )
        .await;
        assert!(!done.failed, "{done:?}");
    });
}
