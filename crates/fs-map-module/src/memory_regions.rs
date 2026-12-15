//! The offline regions in memory.
//!
//! Pattern: Repository (in memory) - behind the same port as the object store; it keeps the SAME content form (`region_content`).
//! Several handles over one backing stand for several people on one store: each handle acts for its own person and sees only
//! that person's regions.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use fs_kernel_types::{PersonRef, Revision, Utc};
use serde_json::Value;

use crate::region_content::{from_value, to_value};
use crate::{
    OfflineRegion, PageRequest, RecordLimit, RegionId, RegionPage, Regions, StateKinds,
    StoreProblem, StoredRegion,
};

struct Row {
    id: RegionId,
    owner: PersonRef,
    name: String,
    value: Value,
    revision: u64,
}

/// Pattern: Repository - the regions of one person in memory, over a backing that other handles may share.
pub struct MemoryRegions {
    rows: Arc<Mutex<Vec<Row>>>,
    owner: PersonRef,
    states: Arc<StateKinds>,
    record: RecordLimit,
}

impl MemoryRegions {
    /// An empty store acting for `owner`.
    #[must_use]
    pub fn new(owner: PersonRef, states: StateKinds, record: RecordLimit) -> Self {
        Self {
            rows: Arc::new(Mutex::new(Vec::new())),
            owner,
            states: Arc::new(states),
            record,
        }
    }

    /// Another handle over the same backing, acting for `owner`.
    #[must_use]
    pub fn acting_for(&self, owner: PersonRef) -> Self {
        Self {
            rows: Arc::clone(&self.rows),
            owner,
            states: Arc::clone(&self.states),
            record: self.record,
        }
    }

    fn rows(&self) -> std::sync::MutexGuard<'_, Vec<Row>> {
        self.rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn stored(&self, row: &Row) -> Result<StoredRegion, StoreProblem> {
        Ok(StoredRegion {
            id: row.id,
            revision: Revision(row.revision),
            updated: Utc::from_millis(0),
            region: from_value(&row.name, &row.value, &self.states)?,
        })
    }
}

#[async_trait]
impl Regions for MemoryRegions {
    async fn create(&self, region: OfflineRegion) -> Result<StoredRegion, StoreProblem> {
        let value = to_value(&region, self.record)?;
        let row = Row {
            id: region.id(),
            owner: self.owner.clone(),
            name: region.name().as_str().to_owned(),
            value,
            revision: 1,
        };
        let mut rows = self.rows();
        if rows.iter().any(|r| r.id == row.id) {
            return Err(StoreProblem::Unavailable("the id is taken".to_owned()));
        }
        let stored = self.stored(&row)?;
        rows.push(row);
        Ok(stored)
    }

    async fn get(&self, id: &RegionId) -> Result<StoredRegion, StoreProblem> {
        let rows = self.rows();
        let row = rows
            .iter()
            .find(|r| r.id == *id && r.owner == self.owner)
            .ok_or(StoreProblem::NotFound)?;
        self.stored(row)
    }

    async fn list(&self, page: PageRequest) -> Result<RegionPage, StoreProblem> {
        let rows = self.rows();
        let own: Vec<&Row> = rows.iter().filter(|r| r.owner == self.owner).collect();
        let items = own
            .iter()
            .skip(page.skip)
            .take(page.take)
            .map(|row| self.stored(row))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(RegionPage {
            items,
            total: own.len(),
        })
    }

    async fn replace(
        &self,
        id: &RegionId,
        expect: Revision,
        region: OfflineRegion,
    ) -> Result<StoredRegion, StoreProblem> {
        let value = to_value(&region, self.record)?;
        let mut rows = self.rows();
        let row = rows
            .iter_mut()
            .find(|r| r.id == *id && r.owner == self.owner)
            .ok_or(StoreProblem::NotFound)?;
        if row.revision != expect.0 {
            return Err(StoreProblem::Conflict {
                current: Revision(row.revision),
            });
        }
        region.name().as_str().clone_into(&mut row.name);
        row.value = value;
        row.revision += 1;
        self.stored(row)
    }

    async fn delete(&self, id: &RegionId, expect: Revision) -> Result<(), StoreProblem> {
        let mut rows = self.rows();
        let at = rows
            .iter()
            .position(|r| r.id == *id && r.owner == self.owner)
            .ok_or(StoreProblem::NotFound)?;
        if rows[at].revision != expect.0 {
            return Err(StoreProblem::Conflict {
                current: Revision(rows[at].revision),
            });
        }
        rows.remove(at);
        Ok(())
    }
}
