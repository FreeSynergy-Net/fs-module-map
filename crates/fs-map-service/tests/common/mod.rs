//! Shared by the tests: a real service over a store in memory, one `invoke`, one page.
#![allow(dead_code)]

use std::sync::Arc;

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::PersonRef;
use fs_map_module::region_kit::FakeFiles;
use fs_map_module::{LayerKinds, StateKinds};
use fs_map_service::{Limits, MapCore, MapService};
use fs_map_store::{ObjectMaps, ObjectRegions};
use fs_objects::testing::{options, owner};
use fs_objects::{By, TursoStore};
use fs_rpc::{ActorOfConnection, FixedPerson, Ports};
use tokio::sync::oneshot;

/// The owner of the tests.
pub fn me() -> PersonRef {
    owner()
}

/// A second person: not the owner of the module.
pub fn other() -> PersonRef {
    use fs_kernel_types::{BasicValue as _, PersonArt, Reference};
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-00000000000b").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// Serve the module of `me()` to a connection whose caller is the person `caller` (not the owner): the rules must refuse it.
pub async fn serve_as_stranger(
    dir: &std::path::Path,
    caller: PersonRef,
) -> (std::path::PathBuf, oneshot::Sender<()>) {
    serve_with(dir, caller, fs_rpc::OsUserIsPerson, Limits::standard()).await
}

/// Serve the module for `owner` on `map.sock` in `dir`; `actor` says person or bot. The rules are those of `me()`.
pub async fn serve(
    dir: &std::path::Path,
    owner: PersonRef,
    actor: impl ActorOfConnection + 'static,
) -> (std::path::PathBuf, oneshot::Sender<()>) {
    serve_with(dir, owner, actor, Limits::standard()).await
}

/// The same with other limits.
pub async fn serve_with(
    dir: &std::path::Path,
    owner: PersonRef,
    actor: impl ActorOfConnection + 'static,
    limits: Limits,
) -> (std::path::PathBuf, oneshot::Sender<()>) {
    serve_files(dir, owner, actor, limits, FakeFiles::default()).await
}

/// The same with a files store that holds what the test says (the seam of `region.finished`).
pub async fn serve_files(
    dir: &std::path::Path,
    owner: PersonRef,
    actor: impl ActorOfConnection + 'static,
    limits: Limits,
    files: FakeFiles,
) -> (std::path::PathBuf, oneshot::Sender<()>) {
    let store = Arc::new(TursoStore::open_with(":memory:", options()).await.unwrap());
    let by = By::new("urn:fs:test", me());
    let maps = ObjectMaps::new(
        Arc::clone(&store),
        by.clone(),
        LayerKinds::standard(),
        limits.maps,
    );
    let regions = ObjectRegions::new(store, by, StateKinds::standard(), limits.regions.record());
    let core = MapCore::new(
        maps,
        Box::new(regions),
        Box::new(files),
        me(),
        LayerKinds::standard(),
        limits,
        Box::new(OwnerOnly::new(me())),
    );
    let service = MapService::guarding(core, Ports::new(actor, FixedPerson(owner)), |_| {});
    let socket = dir.join("map.sock");
    let bound = fs_rpc::bind_socket(&socket).await.unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    tokio::task::spawn_local(async move {
        let _ = fs_rpc::serve_callers(bound, service, async {
            let _ = stopped.await;
        })
        .await;
    });
    (socket, stop)
}

/// The answer of one `invoke`.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub failed: bool,
    pub kind: String,
    pub detail: String,
    pub record: String,
    pub text: String,
}

/// One call; `expect` is the revision the caller saw (empty = none).
pub async fn invoke(
    source: &form_source::Client,
    command: &str,
    record: &str,
    pairs: &[(&str, &str)],
    expect: &str,
) -> Answer {
    macro_rules! run {
        ($request:ident, |$q:ident| $set:expr) => {{
            {
                let mut p = $request.get();
                p.set_command(command);
                p.set_record(record);
                let mut args = p.reborrow().init_args(u32::try_from(pairs.len()).unwrap());
                for (i, (k, v)) in pairs.iter().enumerate() {
                    let mut a = args.reborrow().get(u32::try_from(i).unwrap());
                    a.set_path(k);
                    a.set_text(v);
                }
                let $q = &mut p;
                let () = $set;
            }
            let answer = $request.send().promise.await.unwrap();
            let answer = answer.get().unwrap();
            let text = |r: capnp::Result<capnp::text::Reader<'_>>| r.unwrap().to_string().unwrap();
            Answer {
                failed: answer.get_failed(),
                kind: text(answer.get_problem().unwrap().get_type()),
                detail: text(answer.get_problem().unwrap().get_detail()),
                record: text(answer.get_result().unwrap().get_record()),
                text: text(answer.get_result().unwrap().get_text()),
            }
        }};
    }
    if expect.is_empty() {
        let mut request = source.invoke_request();
        run!(request, |_q| ())
    } else {
        let mut request = source.invoke_if_request();
        run!(request, |q| q.set_expect(expect))
    }
}

/// One record: id, the commands it may run, the values by field name, the revision.
pub type Row = (String, Vec<String>, Vec<(String, String)>, String);

/// One page: rows, the commands of the set, the exact total and the cursor of the next page.
pub struct Shown {
    pub rows: Vec<Row>,
    pub may: Vec<String>,
    pub total: Option<u64>,
    pub next: String,
}

pub fn field<'a>(row: &'a Row, name: &str) -> &'a str {
    row.2
        .iter()
        .find(|(p, _)| p == name)
        .map_or("", |(_, t)| t.as_str())
}

pub async fn page_with(
    source: &form_source::Client,
    form: &str,
    scope: &str,
    cursor: &str,
    limit: u32,
) -> Result<Shown, capnp::Error> {
    let mut request = source.page_request();
    {
        let mut p = request.get();
        p.set_form(form);
        p.set_scope(scope);
        p.set_limit(limit);
        p.init_cursor().set_opaque(cursor.as_bytes());
    }
    let answer = request.send().promise.await?;
    let answer = answer.get()?;
    let next = String::from_utf8(answer.get_next()?.get_opaque()?.to_vec()).unwrap();
    let page = answer.get_page()?;
    let texts = |l: capnp::text_list::Reader<'_>| {
        l.iter()
            .map(|t| t?.to_string().map_err(capnp::Error::from))
            .collect::<capnp::Result<Vec<_>>>()
    };
    let mut rows = Vec::new();
    for r in page.get_records()? {
        let values = r
            .get_values()?
            .iter()
            .map(|v| Ok((v.get_path()?.to_string()?, v.get_text()?.to_string()?)))
            .collect::<capnp::Result<Vec<_>>>()?;
        rows.push((
            r.get_id()?.to_string()?,
            texts(r.get_may()?)?,
            values,
            r.get_revision()?.to_string()?,
        ));
    }
    Ok(Shown {
        rows,
        may: texts(page.get_may()?)?,
        total: page.get_has_total().then(|| page.get_total()),
        next,
    })
}

pub const ROWS: &str = "rows@1.0.0";
pub const RECORD: &str = "single-record@1.2.0";
/// The coordinates the scenarios use: a refusal must never contain them.
pub const CREATE: [(&str, &str); 4] = [
    ("name", " Hiking "),
    ("lat", "52.5"),
    ("lon", "13.4"),
    ("zoom", "5"),
];

#[allow(unused_macros)]
macro_rules! connected {
    ($s:ident, $body:block) => {{
        let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
        LocalSet::new()
            .run_until(async {
                let (socket, _stop) = serve(dir.path(), me(), OsUserIsPerson).await;
                let c = fs_rpc::connect::<form_source::Client>(&socket)
                    .await
                    .unwrap();
                let $s = &c.client;
                $body
            })
            .await;
    }};
}

/// The area the scenarios use: a refusal must never contain these numbers.
pub const AREA: [(&str, &str); 6] = [
    ("area.west", "5.5"),
    ("area.south", "47.25"),
    ("area.east", "15.5"),
    ("area.north", "55.25"),
    ("zoom.min", "3"),
    ("zoom.max", "5"),
];

pub fn create_args(name: &str) -> Vec<(&str, &str)> {
    let mut args = vec![("name", name), ("source", "source.osm")];
    args.extend(AREA);
    args
}

#[allow(unused_macros)]
macro_rules! connected_files {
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

pub const SHA: &str = "0101010101010101010101010101010101010101010101010101010101010101";

pub fn file_args<'a>(id: &'a str, sha: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("id", id),
        ("file.iri", "https://example.org/files/1"),
        ("file.sha256", sha),
        ("file.media-type", "application/vnd.pmtiles"),
        ("bytes", "4096"),
    ]
}

pub fn the_file() -> fs_kernel_types::FileRef {
    fs_map_module::file_ref_of(
        "https://example.org/files/1",
        SHA,
        "application/vnd.pmtiles",
    )
    .unwrap()
}
