//! An offline region.
//!
//! Pattern: Aggregate with State - the person's WISH for an offline package of an area and its state; nothing else. The
//! host runs the download and tells the state; this record holds no source, no network and no profile choice.

use fs_geo::Bounds;
use fs_kernel_decision::Ruling;
use fs_tiles::{Coverage, RegionName, ZoomRange};

use crate::region_state::Next;
use crate::{
    Estimate, MapCode, Planned, Progress, Refusal, RegionId, RegionState, SourceName, Verdict,
};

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

    /// A region read back from a store, in the state it was kept in.
    #[must_use]
    pub fn kept(
        id: RegionId,
        name: RegionName,
        area: Bounds,
        zooms: ZoomRange,
        source: SourceName,
        state: Box<dyn RegionState>,
    ) -> Self {
        Self {
            id,
            name,
            area,
            zooms,
            source,
            state,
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

    /// The host's report: the state decides what it becomes; yes when the region moved on, no (`unfit`) when the report does
    /// not fit the state.
    pub fn told(&mut self, progress: &Progress) -> Verdict {
        // The plan is the region's own (area and zooms): a report of more tiles than the plan holds is refused before the state
        // is told. Terms and limits are the host's `RegionDownload`; only this count is repeated, from `plan()`, never asked of a source.
        if let Progress::Advanced { tiles, .. } = progress
            && *tiles > self.plan().tiles()
        {
            return Ruling::No(Refusal::new(MapCode::Unfit));
        }
        let next = self.state.told(progress);
        self.moved(next)
    }

    /// The wish to run the order: tells the state (the host runs it, the module only records it).
    pub fn start(&mut self) -> Verdict {
        let next = self.state.start();
        self.moved(next)
    }

    /// The wish to stop: tells the state.
    pub fn cancel(&mut self) -> Verdict {
        let next = self.state.cancel();
        self.moved(next)
    }

    /// The wish to run the order again: tells the state.
    pub fn retry(&mut self) -> Verdict {
        let next = self.state.retry();
        self.moved(next)
    }

    /// The wish to delete the record: tells the state; the caller removes the record on yes.
    pub fn remove(&self) -> Verdict {
        self.state.remove()
    }

    /// Takes the state a state answered with; every other answer passes through and changes nothing.
    fn moved(&mut self, next: Next) -> Verdict {
        match next {
            Ruling::Yes(state) => {
                self.state = state;
                Ruling::Yes(())
            }
            Ruling::No(why) => Ruling::No(why),
            Ruling::Nothing => Ruling::Nothing,
            Ruling::NotYet(pending) => Ruling::NotYet(pending),
        }
    }
}
