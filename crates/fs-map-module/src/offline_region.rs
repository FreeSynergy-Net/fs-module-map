//! An offline region.
//!
//! Pattern: Aggregate with State - the person's WISH for an offline package of an area and its state; nothing else. The
//! host runs the download and tells the state; this record holds no source, no network and no profile choice.

use fs_geo::Bounds;
use fs_tiles::{Coverage, RegionName, ZoomRange};

use crate::{Estimate, Planned, Progress, RegionId, RegionState, SourceName, Verdict};

/// Pattern: Aggregate - one offline region order: id, name, area, zoom range, the source by name and the state object.
#[derive(Debug)]
pub struct OfflineRegion {
    id: RegionId,
    name: RegionName,
    area: Bounds,
    zooms: ZoomRange,
    source: SourceName,
    state: Box<dyn RegionState>,
}

impl OfflineRegion {
    /// A new order, `Planned`.
    #[must_use]
    pub fn new(
        id: RegionId,
        name: RegionName,
        area: Bounds,
        zooms: ZoomRange,
        source: SourceName,
    ) -> Self {
        Self {
            id,
            name,
            area,
            zooms,
            source,
            state: Box::new(Planned),
        }
    }

    /// The id.
    #[must_use]
    pub const fn id(&self) -> RegionId {
        self.id
    }

    /// The name.
    #[must_use]
    pub const fn name(&self) -> &RegionName {
        &self.name
    }

    /// The area.
    #[must_use]
    pub const fn area(&self) -> &Bounds {
        &self.area
    }

    /// The zoom range.
    #[must_use]
    pub const fn zooms(&self) -> ZoomRange {
        self.zooms
    }

    /// The source, by its name in the host's source list.
    #[must_use]
    pub const fn source(&self) -> &SourceName {
        &self.source
    }

    /// The state object.
    #[must_use]
    pub fn state(&self) -> &dyn RegionState {
        self.state.as_ref()
    }

    /// The number of tiles this region would hold, counted from the area and the zooms only: no source, no request, no
    /// profile (`Coverage`). Terms, zoom and too-many-tiles verdicts come only from the host's `RegionDownload::new` and are
    /// stored as `Failed(code)`; nothing of them is repeated here.
    #[must_use]
    pub fn plan(&self) -> Estimate {
        let coverage = Coverage::new(&self.area, self.zooms);
        Estimate::new(coverage.count(), coverage.per_zoom())
    }

    /// The host's report: the state decides what it becomes; yes when the region moved on.
    pub fn told(&mut self, _progress: &Progress) -> Verdict {
        todo!("MP-3: self.state.told(progress), replace the state on yes")
    }

    /// The wish to stop: tells the state.
    pub fn cancel(&mut self) -> Verdict {
        todo!("MP-3: self.state.cancel(), replace the state on yes")
    }

    /// The wish to run the order again: tells the state.
    pub fn retry(&mut self) -> Verdict {
        todo!("MP-3: self.state.retry(), replace the state on yes")
    }

    /// The wish to delete the record: tells the state; the caller removes the record on yes.
    pub fn remove(&self) -> Verdict {
        todo!("MP-3: self.state.remove()")
    }
}
