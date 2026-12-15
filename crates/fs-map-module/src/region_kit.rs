//! The rows every store of the port `Regions` must pass, and a fake of the files seam.
//!
//! Pattern: Conformance Kit (Template Method) + Fake - one function runs every row on fresh stores; the rows say what the port
//! promises (including what it never tells another person). Behind the feature `conformance`.

use std::future::Future;
use std::sync::Mutex;

use async_trait::async_trait;
use fs_kernel_decision::Ruling;
use fs_kernel_storage::{Entry, EntryId, Kind};
use fs_kernel_types::{FileRef, ObjectId, PersonRef, Revision};
use fs_tiles::ByteSize;

use crate::kit::sample_region;
use crate::{
    NotFound, OfflineRegion, PageRequest, RecordLimit, RegionId, Regions, StatByRef, StoreProblem,
};

/// Pattern: Fake - a files store that holds what a test puts in (the real adapter is a card).
#[derive(Default)]
pub struct FakeFiles {
    held: Mutex<Vec<Entry>>,
}

impl FakeFiles {
    /// The fake with `file` held for `owner`, its size unknown.
    #[must_use]
    pub fn holding(self, file: &FileRef, owner: PersonRef) -> Self {
        self.keep(file, owner, None)
    }

    /// The fake with `file` held for `owner`, its size known to be `bytes`.
    #[must_use]
    pub fn holding_sized(self, file: &FileRef, owner: PersonRef, bytes: ByteSize) -> Self {
        self.keep(file, owner, Some(bytes))
    }

    fn keep(self, file: &FileRef, owner: PersonRef, bytes: Option<ByteSize>) -> Self {
        self.held.lock().expect("not poisoned").push(Entry {
            id: EntryId("kit-file".to_owned()),
            name: "region.pmtiles".to_owned(),
            kind: Kind::File,
            size: bytes.map(ByteSize::bytes),
            modified: None,
            media_type: Some(file.media_type.clone()),
            file_ref: Some(file.clone()),
            owner,
            etag: None,
            link_target: None,
            generator: None,
        });
        self
    }
}

#[async_trait]
impl StatByRef for FakeFiles {
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Entry, NotFound> {
        self.held
            .lock()
            .expect("not poisoned")
            .iter()
            .find(|entry| entry.file_ref.as_ref() == Some(file))
            .cloned()
            .ok_or(NotFound)
    }
}

fn coordinates_in(problem: &StoreProblem) -> bool {
    let text = format!("{problem} {problem:?}");
    text.contains("47") || text.contains("55") || text.contains("Kit region")
}

/// Runs every row. `make` gives (asynchronously), for the record limit it is told, two handles over ONE fresh backing: the first
/// acts for person A, the second for person B.
///
/// # Panics
/// A row that the store does not meet.
pub async fn run<S, F, Fut>(make: F)
where
    S: Regions,
    F: Fn(RecordLimit) -> Fut,
    Fut: Future<Output = (S, S)>,
{
    every_state_reads_back(&make(RecordLimit::standard()).await.0).await;
    replace_counts_up_and_stale_is_a_conflict(&make(RecordLimit::standard()).await.0).await;
    list_is_only_the_callers_own(&make(RecordLimit::standard()).await).await;
    another_persons_region_is_no_region(&make(RecordLimit::standard()).await).await;
    delete_names_the_revision(&make(RecordLimit::standard()).await.0).await;
    oversize_region_is_refused_and_refusals_carry_no_bounds(&make).await;
}

async fn every_state_reads_back(store: &impl Regions) {
    for state in [
        "region.planned",
        "region.downloading",
        "region.ready",
        "region.failed",
        "region.cancelled",
    ] {
        let region = sample_region(state);
        let before = region.state().to_as2();
        let made = store.create(region).await.unwrap();
        assert_eq!(made.revision, Revision(1));
        let read = store.get(&made.id).await.unwrap();
        assert_eq!(
            read.region.state().to_as2(),
            before,
            "{state} comes back with what it held"
        );
        assert_eq!(
            read.region.plan().tiles(),
            made.region.plan().tiles(),
            "the area and zooms come back"
        );
    }
}

async fn replace_counts_up_and_stale_is_a_conflict(store: &impl Regions) {
    let made = store.create(sample_region("region.planned")).await.unwrap();
    let mut moved = made.region;
    assert_eq!(moved.start(), Ruling::Yes(()));
    let again = store.replace(&made.id, made.revision, moved).await.unwrap();
    assert_eq!(again.revision, Revision(2));
    assert_eq!(
        again.region.state().name().to_string(),
        "region.downloading"
    );
    let stale = store
        .replace(&made.id, made.revision, sample_region("region.planned"))
        .await
        .unwrap_err();
    assert_eq!(
        stale,
        StoreProblem::Conflict {
            current: Revision(2)
        }
    );
    assert_eq!(
        store
            .get(&made.id)
            .await
            .unwrap()
            .region
            .state()
            .name()
            .to_string(),
        "region.downloading"
    );
}

async fn list_is_only_the_callers_own<S: Regions>((a, b): &(S, S)) {
    for _ in 0..3 {
        a.create(sample_region("region.planned")).await.unwrap();
    }
    b.create(sample_region("region.planned")).await.unwrap();
    let all = a.list(PageRequest { skip: 0, take: 100 }).await.unwrap();
    assert_eq!(
        (all.total, all.items.len()),
        (3, 3),
        "the count is of the caller's own regions only"
    );
    let second = a.list(PageRequest { skip: 2, take: 2 }).await.unwrap();
    assert_eq!(
        (second.items.len(), second.total),
        (1, 3),
        "paging counts only own regions"
    );
    assert_eq!(
        b.list(PageRequest { skip: 0, take: 100 })
            .await
            .unwrap()
            .total,
        1
    );
}

async fn another_persons_region_is_no_region<S: Regions>((a, b): &(S, S)) {
    let mine = a.create(sample_region("region.planned")).await.unwrap();
    let nowhere = RegionId::new(ObjectId::new());
    let unknown = b.get(&nowhere).await.unwrap_err();
    assert_eq!(
        b.get(&mine.id).await.unwrap_err(),
        unknown,
        "another person's region answers like an unknown id"
    );
    assert_eq!(
        b.replace(&mine.id, mine.revision, sample_region("region.planned"))
            .await
            .unwrap_err(),
        unknown,
        "replace of another person's region answers like an unknown id"
    );
    assert_eq!(
        b.delete(&mine.id, mine.revision).await.unwrap_err(),
        unknown,
        "so does delete"
    );
    assert_eq!(
        a.get(&mine.id).await.unwrap().revision,
        Revision(1),
        "the owner's region is unchanged"
    );
}

async fn delete_names_the_revision(store: &impl Regions) {
    let made = store
        .create(sample_region("region.cancelled"))
        .await
        .unwrap();
    assert_eq!(
        store.delete(&made.id, Revision(9)).await.unwrap_err(),
        StoreProblem::Conflict {
            current: Revision(1)
        }
    );
    store.delete(&made.id, made.revision).await.unwrap();
    assert_eq!(
        store.get(&made.id).await.unwrap_err(),
        StoreProblem::NotFound
    );
}

async fn oversize_region_is_refused_and_refusals_carry_no_bounds<
    S: Regions,
    F: Fn(RecordLimit) -> Fut,
    Fut: Future<Output = (S, S)>,
>(
    make: &F,
) {
    let (small, other) = make(RecordLimit::new(60)).await;
    let too_large = small
        .create(sample_region("region.ready"))
        .await
        .unwrap_err();
    assert_eq!(too_large, StoreProblem::TooLarge);
    assert_eq!(
        small
            .list(PageRequest { skip: 0, take: 10 })
            .await
            .unwrap()
            .total,
        0,
        "nothing was kept"
    );
    let (fresh, _) = make(RecordLimit::standard()).await;
    let kept = fresh.create(sample_region("region.planned")).await.unwrap();
    let conflict = fresh
        .replace(&kept.id, Revision(99), sample_region("region.planned"))
        .await
        .unwrap_err();
    let missing = other
        .get(&RegionId::new(ObjectId::new()))
        .await
        .unwrap_err();
    for problem in [too_large, conflict, missing] {
        assert!(
            !coordinates_in(&problem),
            "a refusal must not carry the area or the name"
        );
    }
    let _: Option<OfflineRegion> = None;
}
