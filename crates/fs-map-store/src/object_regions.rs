//! The port `Regions` over any store of `fs-objects`.
//!
//! Pattern: Repository (over the object model) - behind the same port as the memory store; the id of the record IS the id of the
//! region, the compare-and-set is the `expect` of the store's `write_by`. A store acts for one person: it keeps only objects that
//! person owns (the object model has no query by owner, so it filters here; card).

use std::sync::Arc;

use async_trait::async_trait;
use fs_kernel_types::{Revision, Utc};
use fs_map_module::region_content::{REGION_MEDIA_TYPE, REGION_TYPE, from_value, to_value};
use fs_map_module::{
    OfflineRegion, PageRequest, RecordLimit, RegionId, RegionPage, Regions, StateKinds,
    StoreProblem, StoredRegion,
};
use fs_objects::{By, Envelope, Order, Outcome, Query, Store, StoredObject, Write};

/// The offline regions of one person in an object store; every call acts as `by` and sees only what `by.owner` owns.
pub struct ObjectRegions<S> {
    store: Arc<S>,
    by: By,
    states: StateKinds,
    record: RecordLimit,
}

fn problem_of(why: &fs_objects::Error) -> StoreProblem {
    match why {
        fs_objects::Error::NotFound(_) => StoreProblem::NotFound,
        other => StoreProblem::Unavailable(other.to_string()),
    }
}

impl<S: Store> ObjectRegions<S> {
    /// The regions in `store`, written as `by`, with the states it can read back and the record limit it was told.
    #[must_use]
    pub fn new(store: Arc<S>, by: By, states: StateKinds, record: RecordLimit) -> Self {
        Self {
            store,
            by,
            states,
            record,
        }
    }

    fn owned(&self, object: &StoredObject) -> bool {
        object.envelope.object_type == REGION_TYPE && object.owner.as_ref() == Some(&self.by.owner)
    }

    async fn read(&self, id: &RegionId) -> Result<StoredObject, StoreProblem> {
        let object_id = id.to_string().parse().map_err(|_| StoreProblem::NotFound)?;
        self.store
            .get(object_id)
            .await
            .map_err(|e| problem_of(&e))?
            .filter(|object| self.owned(object))
            .ok_or(StoreProblem::NotFound)
    }

    fn stored(&self, object: &StoredObject) -> Result<StoredRegion, StoreProblem> {
        let region = from_value(&object.envelope.name, &object.content, &self.states)?;
        Ok(StoredRegion {
            id: region.id(),
            revision: Revision(object.rev),
            updated: Utc::from_millis(object.envelope.updated.timestamp_millis()),
            region,
        })
    }

    async fn write(&self, write: Write) -> Result<Outcome, StoreProblem> {
        self.store
            .write_by(&self.by, vec![write])
            .await
            .map_err(|e| problem_of(&e))
    }
}

#[async_trait]
impl<S: Store> Regions for ObjectRegions<S> {
    async fn create(&self, region: OfflineRegion) -> Result<StoredRegion, StoreProblem> {
        let content = to_value(&region, self.record)?;
        let mut envelope = Envelope::new(REGION_TYPE, region.name().as_str());
        envelope.id = region
            .id()
            .to_string()
            .parse()
            .map_err(|_| StoreProblem::Damaged)?;
        let object = StoredObject::new(envelope, REGION_MEDIA_TYPE, content);
        match self
            .write(Write::Put {
                object,
                expect: None,
            })
            .await?
        {
            Outcome::Done(_) => self.get(&region.id()).await,
            _ => Err(StoreProblem::Unavailable(
                "the store did not take the new region".to_owned(),
            )),
        }
    }

    async fn get(&self, id: &RegionId) -> Result<StoredRegion, StoreProblem> {
        self.stored(&self.read(id).await?)
    }

    async fn list(&self, page: PageRequest) -> Result<RegionPage, StoreProblem> {
        let rows = self
            .store
            .query(
                &Query::new()
                    .of_type(REGION_TYPE)
                    .ordered(Order::PublishedAsc),
            )
            .await
            .map_err(|e| problem_of(&e))?;
        let own: Vec<&StoredObject> = rows.iter().filter(|o| self.owned(o)).collect();
        let items = own
            .iter()
            .skip(page.skip)
            .take(page.take)
            .map(|object| self.stored(object))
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
        let content = to_value(&region, self.record)?;
        let mut object = self.read(id).await?;
        region.name().as_str().clone_into(&mut object.envelope.name);
        object.content = content;
        match self
            .write(Write::Put {
                object,
                expect: Some(expect.0),
            })
            .await?
        {
            Outcome::Done(_) => self.get(id).await,
            Outcome::Conflict { .. } => Err(StoreProblem::Conflict {
                current: self.get(id).await?.revision,
            }),
            Outcome::Gone => Err(StoreProblem::NotFound),
            _ => Err(StoreProblem::Unavailable(
                "the store did not take the replace".to_owned(),
            )),
        }
    }

    async fn delete(&self, id: &RegionId, expect: Revision) -> Result<(), StoreProblem> {
        let object = self.read(id).await?;
        let object_id = object.envelope.id;
        match self
            .write(Write::Delete {
                id: object_id,
                expect: Some(expect.0),
            })
            .await?
        {
            Outcome::Done(_) => Ok(()),
            Outcome::Conflict { .. } => Err(StoreProblem::Conflict {
                current: self.get(id).await?.revision,
            }),
            Outcome::Gone => Err(StoreProblem::NotFound),
            _ => Err(StoreProblem::Unavailable(
                "the store did not take the delete".to_owned(),
            )),
        }
    }
}
