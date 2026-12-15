//! The rows every store of the port `Maps` must pass. A crate that implements the port runs them on its own store.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row on fresh stores; the rows say what the port promises
//! (including what it never tells another person) and nothing about where the maps live. Behind the feature `conformance`.

use std::future::Future;

use fs_kernel_decision::Ruling;
use fs_kernel_types::{ObjectId, Revision};

use crate::kit::sample_map;
use crate::{LayerId, MapName};
use crate::{
    Map, MapId, MapLimits, Maps, PageRequest, RecordLimit, SourceName, StoreProblem, TilesLayer,
};
use fs_kernel_types::contract_name::CheckedName;

/// A fixed id of version 7 (a stored id must read back), different for each `n`.
fn layer_id(n: u8) -> LayerId {
    let mut bytes = [0_u8; 16];
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    bytes[15] = n;
    LayerId::new(ObjectId(bytes))
}

/// A map with `layers` tiles layers and a distinctive centre (52.5, 13.4), so a row can look for it in a refusal.
///
/// # Panics
/// Never for the fixed values used here.
#[must_use]
pub fn map_with(name: &str, layers: u8) -> Map {
    let mut map = sample_map_named(name);
    for n in 0..layers {
        let source = SourceName::parse(&format!("source.kit-{n}")).expect("a source name");
        assert_eq!(
            map.add_layer(layer_id(n + 1), Box::new(TilesLayer::new(source))),
            Ruling::Yes(())
        );
    }
    map
}

fn sample_map_named(name: &str) -> Map {
    let sample = sample_map();
    Map::kept(
        MapName::new(name).expect("a name"),
        sample.start(),
        sample.style().clone(),
        sample.sharing().clone(),
        Vec::new(),
    )
}

fn coordinates_in(problem: &StoreProblem) -> bool {
    let text = format!("{problem} {problem:?}");
    text.contains("52.5") || text.contains("13.4")
}

/// Runs every row. `make` gives (asynchronously), for the limits it is told, two handles over ONE fresh backing: the first acts for person A, the
/// second for person B.
///
/// # Panics
/// A row that the store does not meet.
pub async fn run<S, F, Fut>(make: F)
where
    S: Maps,
    F: Fn(MapLimits) -> Fut,
    Fut: Future<Output = (S, S)>,
{
    new_map_reads_back(&make(MapLimits::standard()).await.0).await;
    replace_counts_up_and_stale_is_a_conflict(&make(MapLimits::standard()).await.0).await;
    list_is_only_the_callers_own(&make(MapLimits::standard()).await).await;
    another_persons_map_is_no_map(&make(MapLimits::standard()).await).await;
    oversize_map_is_refused(&make).await;
    refusals_carry_no_coordinates(&make).await;
}

async fn new_map_reads_back(store: &impl Maps) {
    let made = store.create(map_with("Hiking", 2)).await.unwrap();
    assert_eq!(made.revision, Revision(1));
    let read = store.get(&made.id).await.unwrap();
    assert_eq!(read.map.name().as_str(), "Hiking");
    assert_eq!(read.map.layers().len(), 2, "the layers come back");
    let ids: Vec<_> = read.map.layers().iter().map(crate::LayerRef::id).collect();
    assert_eq!(
        ids,
        [layer_id(1), layer_id(2)],
        "in the order they were put"
    );
    assert_eq!(
        read.map.start().centre().lat().to_bits(),
        made.map.start().centre().lat().to_bits()
    );
}

async fn replace_counts_up_and_stale_is_a_conflict(store: &impl Maps) {
    let made = store.create(map_with("A", 1)).await.unwrap();
    let again = store
        .replace(&made.id, made.revision, map_with("A", 2))
        .await
        .unwrap();
    assert_eq!(again.revision, Revision(2));
    assert_eq!(again.map.layers().len(), 2);
    let stale = store
        .replace(&made.id, made.revision, map_with("A", 3))
        .await
        .unwrap_err();
    assert_eq!(
        stale,
        StoreProblem::Conflict {
            current: Revision(2)
        }
    );
    assert_eq!(
        store.get(&made.id).await.unwrap().map.layers().len(),
        2,
        "a refused replace changes nothing"
    );
}

async fn list_is_only_the_callers_own<S: Maps>((a, b): &(S, S)) {
    for n in ["one", "two", "three"] {
        a.create(map_with(n, 0)).await.unwrap();
    }
    b.create(map_with("foreign", 0)).await.unwrap();
    let all = a.list(PageRequest { skip: 0, take: 100 }).await.unwrap();
    assert_eq!(all.total, 3, "the count is of the caller's own maps only");
    assert_eq!(all.items.len(), 3);
    let second = a.list(PageRequest { skip: 2, take: 2 }).await.unwrap();
    assert_eq!(
        (second.items.len(), second.total),
        (1, 3),
        "paging counts only own maps"
    );
    let theirs = b.list(PageRequest { skip: 0, take: 100 }).await.unwrap();
    assert_eq!(theirs.total, 1);
    assert_eq!(theirs.items[0].map.name().as_str(), "foreign");
}

async fn another_persons_map_is_no_map<S: Maps>((a, b): &(S, S)) {
    let mine = a.create(map_with("private", 1)).await.unwrap();
    let nowhere = MapId::new(ObjectId::new());
    let unknown = b.get(&nowhere).await.unwrap_err();
    let foreign = b.get(&mine.id).await.unwrap_err();
    assert_eq!(
        foreign, unknown,
        "another person's map answers exactly like an unknown id"
    );
    let replaced = b
        .replace(&mine.id, mine.revision, map_with("taken", 0))
        .await
        .unwrap_err();
    assert_eq!(
        replaced, unknown,
        "replace of another person's map answers like an unknown id"
    );
    let still = a.get(&mine.id).await.unwrap();
    assert_eq!(
        (still.revision, still.map.name().as_str()),
        (Revision(1), "private")
    );
}

async fn oversize_map_is_refused<S: Maps, F: Fn(MapLimits) -> Fut, Fut: Future<Output = (S, S)>>(
    make: &F,
) {
    let small = MapLimits {
        record: RecordLimit::new(120),
        ..MapLimits::standard()
    };
    let (store, _) = make(small).await;
    assert_eq!(
        store.create(map_with("big", 3)).await.unwrap_err(),
        StoreProblem::TooLarge
    );
    assert_eq!(
        store
            .list(PageRequest { skip: 0, take: 10 })
            .await
            .unwrap()
            .total,
        0,
        "nothing was kept"
    );
}

async fn refusals_carry_no_coordinates<
    S: Maps,
    F: Fn(MapLimits) -> Fut,
    Fut: Future<Output = (S, S)>,
>(
    make: &F,
) {
    let (store, other) = make(MapLimits {
        record: RecordLimit::new(120),
        ..MapLimits::standard()
    })
    .await;
    let too_large = store.create(map_with("big", 3)).await.unwrap_err();
    let (fresh, _) = make(MapLimits::standard()).await;
    let kept = fresh.create(map_with("m", 1)).await.unwrap();
    let conflict = fresh
        .replace(&kept.id, Revision(99), map_with("m", 1))
        .await
        .unwrap_err();
    let missing = other.get(&MapId::new(ObjectId::new())).await.unwrap_err();
    for problem in [too_large, conflict, missing] {
        assert!(
            !coordinates_in(&problem),
            "a refusal must not carry the start view"
        );
    }
}
