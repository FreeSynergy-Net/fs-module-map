//! The map service at the door: an unknown id and a garbled scope answer alike, and a bot and another person are refused.
//!
//! Pattern: Scenario test - a real `Guarded<MapCore>` over the object store in memory, called over the socket like a frontend.
#![cfg(unix)]

#[macro_use]
mod common;

use common::{CREATE, RECORD, ROWS, invoke, me, page_with, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{AllBots, OsUserIsPerson};
use tokio::task::LocalSet;

#[tokio::test(flavor = "current_thread")]
async fn an_unknown_id_and_a_garbled_scope_answer_alike_and_no_refusal_names_the_view() {
    connected!(s, {
        let made = invoke(s, "map.create", "", &CREATE, "").await;
        let nowhere = "01900000-0000-7000-8000-0000000000ff";
        let unknown = invoke(s, "map.get", nowhere, &[], "").await;
        let garbled = page_with(s, RECORD, "not-an-id", "", 0).await;
        assert!(
            unknown.failed && unknown.kind == "form-source-unknown-record",
            "{unknown:?}"
        );
        assert!(garbled.is_err());
        let stale = invoke(s, "map.update", &made.record, &[("name", "q")], "9").await;
        for refusal in [&unknown, &stale] {
            assert!(refusal.failed);
            let said = format!("{} {}", refusal.kind, refusal.detail);
            assert!(
                !said.contains("52.5") && !said.contains("13.4"),
                "a refusal named the view: {said}"
            );
        }
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_and_another_person_are_refused_at_the_door() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), AllBots).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let made = invoke(&c.client, "map.create", "", &CREATE, "").await;
            assert!(
                made.failed && made.kind == "form-source-forbidden",
                "{made:?}"
            );
            assert!(page_with(&c.client, ROWS, "all", "", 0).await.is_err());
        })
        .await;
    let other_dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            // The connection says the caller is a person who is not the owner of the module.
            let (socket, _stop) =
                common::serve_as_stranger(other_dir.path(), common::other()).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let made = invoke(&c.client, "map.create", "", &CREATE, "").await;
            assert!(
                made.failed && made.kind == "form-source-forbidden",
                "{made:?}"
            );
            // A page of someone else is an empty page: the rules hide that anything is there.
            let seen = page_with(&c.client, ROWS, "all", "", 0).await.unwrap();
            assert!(
                seen.rows.is_empty() && seen.may.is_empty(),
                "a stranger saw something"
            );
        })
        .await;
}
