//! The port of the offline regions: what the module needs from a store, and nothing about where the regions live.
//!
//! Pattern: Repository - one async trait; the object-model store and the memory store both stand behind it. A store acts for ONE
//! person: every call sees only that person's regions, and another person's region answers like an unknown id. A region is the
//! person's wish and its state; the finished file is the host's (the state holds a `FileRef`).

use async_trait::async_trait;
use fs_kernel_types::{Revision, Utc};

use crate::{OfflineRegion, PageRequest, RegionId, StoreProblem};

/// A region as the store keeps it: with its id, its revision (the `rev` of the record) and the time of the last write.
#[derive(Debug)]
pub struct StoredRegion {
    /// The id of the record.
    pub id: RegionId,
    /// The revision now; a replace names the one it was read at.
    pub revision: Revision,
    /// When it was last written (the clock of the store).
    pub updated: Utc,
    /// The region.
    pub region: OfflineRegion,
}

/// A page of the caller's regions and how many regions the caller has in all.
#[derive(Debug)]
pub struct RegionPage {
    /// The regions of the page, in the order they were made.
    pub items: Vec<StoredRegion>,
    /// All regions of the CALLER (never a count of anyone else's).
    pub total: usize,
}

/// The store of offline regions of one person. Every call is one unit: it happens whole or not at all.
#[async_trait]
pub trait Regions: Send + Sync {
    /// Keeps a new region; its revision is the first. The id is the one the region carries.
    ///
    /// # Errors
    /// [`StoreProblem::TooLarge`], or what the store cannot take.
    async fn create(&self, region: OfflineRegion) -> Result<StoredRegion, StoreProblem>;

    /// One region of the caller.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`] for an unknown id and for a region of someone else, alike.
    async fn get(&self, id: &RegionId) -> Result<StoredRegion, StoreProblem>;

    /// A page of the caller's own regions.
    ///
    /// # Errors
    /// What the store cannot read.
    async fn list(&self, page: PageRequest) -> Result<RegionPage, StoreProblem>;

    /// Replaces a region of the caller if it is still at the revision `expect`.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`] (also for someone else's region), [`StoreProblem::Conflict`] with the revision now, or
    /// [`StoreProblem::TooLarge`]; nothing is changed.
    async fn replace(
        &self,
        id: &RegionId,
        expect: Revision,
        region: OfflineRegion,
    ) -> Result<StoredRegion, StoreProblem>;

    /// Deletes a region of the caller if it is still at the revision `expect` (the region has already said it may be removed).
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`] (also for someone else's region) or [`StoreProblem::Conflict`]; nothing is changed.
    async fn delete(&self, id: &RegionId, expect: Revision) -> Result<(), StoreProblem>;
}
