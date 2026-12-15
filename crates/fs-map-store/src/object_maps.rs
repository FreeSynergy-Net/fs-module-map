//! The port `Maps` over any store of `fs-objects`.
//!
//! Pattern: Repository (over the object model) - behind the same port as the memory store; the compare-and-set of the replace is the
//! `expect` of the store's `write_by`, so a revision is never kept twice. The record is the one `content` form of the module crate,
//! so both stores keep the same thing. Deviation: the object store stamps its own clock, so `updated` is the time of the store.
//! Privacy: the object model has no query by owner, so the store reads the maps of the type `Map` and keeps only those whose
//! `owner` is the person it acts for; a person has few maps, and no row of another person leaves this file.

use std::sync::Arc;

use async_trait::async_trait;
use fs_kernel_types::{Revision, Utc};
use fs_map_module::content::{MAP_TYPE, MEDIA_TYPE, from_value, to_value};
use fs_map_module::{
    LayerKinds, Map, MapId, MapLimits, MapPage, Maps, PageRequest, StoreProblem, StoredMap,
};
use fs_objects::{By, Envelope, Order, Outcome, Query, Store, StoredObject, Write};

/// The maps of one person in an object store; every call acts as `by` and sees only what `by.owner` owns.
pub struct ObjectMaps<S> {
    store: Arc<S>,
    by: By,
    kinds: LayerKinds,
    limits: MapLimits,
}

fn problem_of(why: &fs_objects::Error) -> StoreProblem {
    match why {
        fs_objects::Error::NotFound(_) => StoreProblem::NotFound,
        // The text of a backend failure says nothing of a map's content (the store never sees it in an error).
        other => StoreProblem::Unavailable(other.to_string()),
    }
}

impl<S: Store> ObjectMaps<S> {
    /// The maps in `store`, written as `by` (the actor and the owner of what is made), with the layer kinds it can read back and
    /// the `limits` the service was told.
    #[must_use]
    pub fn new(store: Arc<S>, by: By, kinds: LayerKinds, limits: MapLimits) -> Self {
        Self {
            store,
            by,
            kinds,
            limits,
        }
    }

    fn owned(&self, object: &StoredObject) -> bool {
        object.envelope.object_type == MAP_TYPE && object.owner.as_ref() == Some(&self.by.owner)
    }

    async fn read(&self, id: &MapId) -> Result<StoredObject, StoreProblem> {
        let object_id = id.to_string().parse().map_err(|_| StoreProblem::NotFound)?;
        self.store
            .get(object_id)
            .await
            .map_err(|e| problem_of(&e))?
            .filter(|object| self.owned(object))
            .ok_or(StoreProblem::NotFound)
    }

    fn stored(&self, object: &StoredObject) -> Result<StoredMap, StoreProblem> {
        let map = from_value(&object.envelope.name, &object.content, &self.kinds)?
            .with_limit(self.limits.layers);
        Ok(StoredMap {
            id: MapId::parse(&object.envelope.id.to_string()).map_err(|_| StoreProblem::Damaged)?,
            revision: Revision(object.rev),
            updated: Utc::from_millis(object.envelope.updated.timestamp_millis()),
            map,
        })
    }

    async fn write(
        &self,
        object: StoredObject,
        expect: Option<u64>,
    ) -> Result<Outcome, StoreProblem> {
        self.store
            .write_by(&self.by, vec![Write::Put { object, expect }])
            .await
            .map_err(|e| problem_of(&e))
    }

    async fn all_own(&self) -> Result<Vec<StoredObject>, StoreProblem> {
        let rows = self
            .store
            .query(&Query::new().of_type(MAP_TYPE).ordered(Order::PublishedAsc))
            .await
            .map_err(|e| problem_of(&e))?;
        Ok(rows.into_iter().filter(|o| self.owned(o)).collect())
    }
}

#[async_trait]
impl<S: Store> Maps for ObjectMaps<S> {
    async fn create(&self, map: Map) -> Result<StoredMap, StoreProblem> {
        let content = to_value(&map, self.limits.record)?;
        let object = StoredObject::new(
            Envelope::new(MAP_TYPE, map.name().as_str()),
            MEDIA_TYPE,
            content,
        );
        let id =
            MapId::parse(&object.envelope.id.to_string()).map_err(|_| StoreProblem::Damaged)?;
        match self.write(object, None).await? {
            Outcome::Done(_) => self.get(&id).await,
            _ => Err(StoreProblem::Unavailable(
                "the store did not take the new map".to_owned(),
            )),
        }
    }

    async fn get(&self, id: &MapId) -> Result<StoredMap, StoreProblem> {
        self.stored(&self.read(id).await?)
    }

    async fn list(&self, page: PageRequest) -> Result<MapPage, StoreProblem> {
        let own = self.all_own().await?;
        let items = own
            .iter()
            .skip(page.skip)
            .take(page.take)
            .map(|object| self.stored(object))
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
        let content = to_value(&map, self.limits.record)?;
        let mut object = self.read(id).await?;
        map.name().as_str().clone_into(&mut object.envelope.name);
        object.content = content;
        match self.write(object, Some(expect.0)).await? {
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
}
