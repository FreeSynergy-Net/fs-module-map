//! The port of the maps: what the module needs from a store, and nothing about where the maps live.
//!
//! Pattern: Repository - one async trait; the object-model store (`fs-map-store`) and the memory store both stand behind it. A
//! store acts for ONE person: every call sees only that person's maps. There is no delete: a delete without the generic trash
//! would lose data. `OfflineRegion` has no port yet (MP-3).

use async_trait::async_trait;
use fs_kernel_types::{Revision, Utc};

use crate::{Map, MapId, StoreProblem};

/// One page of a list: where it starts and how many at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    /// How many of the caller's maps to skip.
    pub skip: usize,
    /// How many to give at most.
    pub take: usize,
}

/// A map as the store keeps it: with its id, its revision (the `rev` of the record, the one revision of the object model) and
/// the time of the last write.
#[derive(Debug)]
pub struct StoredMap {
    /// The id of the record.
    pub id: MapId,
    /// The revision now; a replace names the one it was read at.
    pub revision: Revision,
    /// When it was last written (the clock of the store).
    pub updated: Utc,
    /// The map.
    pub map: Map,
}

/// A page of the caller's maps and how many maps the caller has in all.
#[derive(Debug)]
pub struct MapPage {
    /// The maps of the page, in the order they were made.
    pub items: Vec<StoredMap>,
    /// All maps of the CALLER (never a count of anyone else's).
    pub total: usize,
}

/// The store of maps of one person. Every call is one unit: it happens whole or not at all.
#[async_trait]
pub trait Maps: Send + Sync {
    /// Keeps a new map; its revision is the first.
    ///
    /// # Errors
    /// [`StoreProblem::TooLarge`], or what the store cannot take.
    async fn create(&self, map: Map) -> Result<StoredMap, StoreProblem>;

    /// One map of the caller.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`] for an unknown id and for a map of someone else, alike.
    async fn get(&self, id: &MapId) -> Result<StoredMap, StoreProblem>;

    /// A page of the caller's own maps.
    ///
    /// # Errors
    /// What the store cannot read.
    async fn list(&self, page: PageRequest) -> Result<MapPage, StoreProblem>;

    /// Replaces a map of the caller if it is still at the revision `expect`.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`] (also for someone else's map), [`StoreProblem::Conflict`] with the revision now, or
    /// [`StoreProblem::TooLarge`]; nothing is changed.
    async fn replace(
        &self,
        id: &MapId,
        expect: Revision,
        map: Map,
    ) -> Result<StoredMap, StoreProblem>;
}
