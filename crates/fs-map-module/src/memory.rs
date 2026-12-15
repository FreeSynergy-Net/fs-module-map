//! The maps in memory.
//!
//! Pattern: Repository (in memory) - behind the same port as the object store; it keeps the SAME content form (`content`), so the
//! two stores cannot differ in what they hold. Several handles over one backing stand for several people on one store: each
//! handle acts for its own person and sees only that person's maps.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use fs_kernel_types::{ObjectId, PersonRef, Revision, Utc};
use serde_json::Value;

use crate::content::{from_value, to_value};
use crate::{
    LayerKinds, Map, MapId, MapLimits, MapPage, Maps, PageRequest, StoreProblem, StoredMap,
};

struct Row {
    id: MapId,
    owner: PersonRef,
    name: String,
    value: Value,
    revision: u64,
}

/// Pattern: Repository - the maps of one person in memory, over a backing that other handles may share.
pub struct MemoryMaps {
    rows: Arc<Mutex<Vec<Row>>>,
    owner: PersonRef,
    kinds: Arc<LayerKinds>,
    limits: MapLimits,
}

impl MemoryMaps {
    /// An empty store acting for `owner`.
    #[must_use]
    pub fn new(owner: PersonRef, kinds: LayerKinds, limits: MapLimits) -> Self {
        Self {
            rows: Arc::new(Mutex::new(Vec::new())),
            owner,
            kinds: Arc::new(kinds),
            limits,
        }
    }

    /// Another handle over the same backing, acting for `owner`: what a second person's session on the store would be.
    #[must_use]
    pub fn acting_for(&self, owner: PersonRef) -> Self {
        Self {
            rows: Arc::clone(&self.rows),
            owner,
            kinds: Arc::clone(&self.kinds),
            limits: self.limits,
        }
    }

    fn rows(&self) -> std::sync::MutexGuard<'_, Vec<Row>> {
        self.rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn stored(&self, row: &Row) -> Result<StoredMap, StoreProblem> {
        let map = from_value(&row.name, &row.value, &self.kinds)?.with_limit(self.limits.layers);
        Ok(StoredMap {
            id: row.id,
            revision: Revision(row.revision),
            updated: Utc::from_millis(0),
            map,
        })
    }
}

#[async_trait]
impl Maps for MemoryMaps {
    async fn create(&self, map: Map) -> Result<StoredMap, StoreProblem> {
        let value = to_value(&map, self.limits.record)?;
        let row = Row {
            id: MapId::new(ObjectId::new()),
            owner: self.owner.clone(),
            name: map.name().as_str().to_owned(),
            value,
            revision: 1,
        };
        let stored = self.stored(&row)?;
        self.rows().push(row);
        Ok(stored)
    }

    async fn get(&self, id: &MapId) -> Result<StoredMap, StoreProblem> {
        let rows = self.rows();
        let row = rows
            .iter()
            .find(|r| r.id == *id && r.owner == self.owner)
            .ok_or(StoreProblem::NotFound)?;
        self.stored(row)
    }

    async fn list(&self, page: PageRequest) -> Result<MapPage, StoreProblem> {
        let rows = self.rows();
        let own: Vec<&Row> = rows.iter().filter(|r| r.owner == self.owner).collect();
        let items = own
            .iter()
            .skip(page.skip)
            .take(page.take)
            .map(|row| self.stored(row))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(MapPage {
            items,
            total: own.len(),
        })
    }

    async fn replace(
        &self,
        id: &MapId,
        expect: Revision,
        map: Map,
    ) -> Result<StoredMap, StoreProblem> {
        let value = to_value(&map, self.limits.record)?;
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
        map.name().as_str().clone_into(&mut row.name);
        row.value = value;
        row.revision += 1;
        self.stored(row)
    }
}
