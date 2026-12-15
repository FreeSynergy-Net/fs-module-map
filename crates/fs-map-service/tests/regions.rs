//! The region commands end to end: the wish, the order, what the host tells, and what nobody learns.
//!
//! Pattern: Scenario test - a real `Guarded<MapCore>` over the object store in memory, called over the socket like a frontend and
//! like the host on the person's own seat.
#![cfg(unix)]

#[macro_use]
mod common;

use common::{AREA, create_args, invoke, me, other, serve_files};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_map_module::region_kit::FakeFiles;
use fs_map_service::Limits;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

const SHA: &str = "0101010101010101010101010101010101010101010101010101010101010101";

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

#[tokio::test(flavor = "current_thread")]
async fn a_region_is_planned_counted_ordered_told_and_finished() {
    connected_files!(s, FakeFiles::default().holding(&the_file(), me()), {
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
    connected_files!(s, theirs, {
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
    connected_files!(s, FakeFiles::default(), {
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
    connected_files!(s, FakeFiles::default(), {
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
