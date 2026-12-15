//! The eleven commands of the offline regions: `region.list`, `region.get`, `region.plan`, `region.create`, `region.download`,
//! `region.cancel`, `region.retry`, `region.remove`, and the three the host tells (`region.progress`, `region.finished`,
//! `region.failed`).
//!
//! Pattern: Command (one method per command over the port `Regions`) - the text values of the wire checked into typed values once
//! (`TileCount`, `ByteSize`, `TileCode`, `FileRef`), the region decides what its state allows (the command only tells it). The
//! module never downloads: `region.download` records the wish, the host on the person's own seat runs it and tells the state back,
//! through the same door and the same owner rules (no other actor kind). A file named by `region.finished` is asked of the files
//! seam first (it must be there and be the owner's; "not there" and "not yours" answer alike).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{ObjectId, Revision};
use fs_map_module::{
    MapCode, Maps, OfflineRegion, PageRequest, Progress, RegionId, SourceName, StoredRegion,
    file_ref_of, tile_code_named,
};
use fs_tiles::{ByteSize, Coverage, RegionName, TileCount, Zoom, ZoomRange};

use crate::args::{bad, number, only};
use crate::commands::{done, given, no_expect, seen, set_only, yes};
use crate::core::MapCore;
use crate::errors::{refusal_of, refusal_of_map};

const LIST_ARGS: [&str; 2] = ["cursor", "limit"];
const ID_ARG: [&str; 1] = ["id"];
const AREA_ARGS: [&str; 6] = [
    "area.west",
    "area.south",
    "area.east",
    "area.north",
    "zoom.min",
    "zoom.max",
];
const CREATE_ARGS: [&str; 8] = [
    "name",
    "source",
    "area.west",
    "area.south",
    "area.east",
    "area.north",
    "zoom.min",
    "zoom.max",
];
const PROGRESS_ARGS: [&str; 3] = ["id", "tiles", "bytes"];
const FINISHED_ARGS: [&str; 5] = ["id", "file.iri", "file.sha256", "file.media-type", "bytes"];
const FAILED_ARGS: [&str; 2] = ["id", "code"];

/// The region a call names: `record` or the argument `id`.
fn region_target(c: &Invocation, id: Option<&String>) -> Result<RegionId, Refusal> {
    let given = |t: Option<&str>| {
        t.map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let one = match (given(c.record.as_deref()), given(id.map(String::as_str))) {
        (Some(r), Some(a))
            if r.trim_start_matches("urn:uuid:") != a.trim_start_matches("urn:uuid:") =>
        {
            return Err(bad("id", "`record` and `id` name different regions"));
        }
        (Some(t), _) | (None, Some(t)) => t,
        (None, None) => return Err(bad("id", "is missing (or the record)")),
    };
    RegionId::parse(&one).map_err(|_| bad("id", "is no id of a region"))
}

fn count(field: &str, text: Option<&str>) -> Result<u64, Refusal> {
    text.ok_or_else(|| bad(field, "is missing"))?
        .parse()
        .map_err(|_| bad(field, "is a whole number"))
}

/// The area and the zoom range the arguments say, the zoom checked against the limits handed in.
fn area_of(
    got: &BTreeMap<String, String>,
    ceiling: &fs_tiles::TileLimits,
) -> Result<(Bounds, ZoomRange), Refusal> {
    let edge = |field: &str| {
        number(
            field,
            given(got, field).ok_or_else(|| bad(field, "is missing"))?,
        )
    };
    let wrong = |field: &str| bad(field, "is no coordinate");
    let area = Bounds::new(
        Longitude::new(edge("area.west")?).map_err(|_| wrong("area.west"))?,
        Latitude::new(edge("area.south")?).map_err(|_| wrong("area.south"))?,
        Longitude::new(edge("area.east")?).map_err(|_| wrong("area.east"))?,
        Latitude::new(edge("area.north")?).map_err(|_| wrong("area.north"))?,
    )
    .map_err(|_| bad("area", "has its south edge north of its north edge"))?;
    let zoom = |field: &str| -> Result<Zoom, Refusal> {
        let level = count(field, given(got, field))?;
        let level = u8::try_from(level).map_err(|_| bad(field, "is out of range"))?;
        Zoom::new(level, ceiling).map_err(|_| bad(field, "is out of range"))
    };
    let range = ZoomRange::new(zoom("zoom.min")?, zoom("zoom.max")?)
        .map_err(|_| bad("zoom", "has its lowest level above its highest"))?;
    Ok((area, range))
}

impl<D: Maps + 'static> MapCore<D> {
    async fn stored_region(&self, id: &RegionId) -> Result<StoredRegion, Refusal> {
        self.regions.get(id).await.map_err(|e| refusal_of(&e))
    }

    async fn kept_region(
        &self,
        id: &RegionId,
        seen: Revision,
        region: OfflineRegion,
    ) -> Result<StoredRegion, Refusal> {
        self.regions
            .replace(id, seen, region)
            .await
            .map_err(|e| refusal_of(&e))
    }

    pub(crate) async fn region_list(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &LIST_ARGS)?;
        no_expect(c)?;
        let skip = match given(&got, "cursor") {
            None => 0,
            Some(c) => c
                .parse::<usize>()
                .map_err(|_| bad("cursor", "is the cursor of a page before"))?,
        };
        let asked = match given(&got, "limit") {
            None => 0,
            Some(l) => l.parse::<u32>().map_err(|_| bad("limit", "is a number"))?,
        };
        let page = self
            .regions
            .list(PageRequest {
                skip,
                take: self.limits.page.of(asked),
            })
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + page.items.len();
        let more = next < page.total;
        Ok(done(
            &if more {
                next.to_string()
            } else {
                String::new()
            },
            &format!(
                "region-list:{}{}",
                page.items.len(),
                if more { ":more" } else { "" }
            ),
        ))
    }

    pub(crate) async fn region_get(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &ID_ARG)?;
        no_expect(c)?;
        let found = self
            .stored_region(&region_target(c, got.get("id"))?)
            .await?;
        Ok(done(&found.id.to_string(), "region-found"))
    }

    /// The tiles of an area at the zooms asked, counted by the library (`Coverage`): no source is asked, nothing is written.
    pub(crate) fn region_plan(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &AREA_ARGS)?;
        set_only(c)?;
        no_expect(c)?;
        let (area, zooms) = area_of(&got, &self.limits.tiles)?;
        let tiles = Coverage::new(&area, zooms).count();
        Ok(done("", &format!("region-plan:{}", tiles.get())))
    }

    pub(crate) async fn region_create(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &CREATE_ARGS)?;
        set_only(c)?;
        no_expect(c)?;
        let name = RegionName::new(given(&got, "name").unwrap_or("")).map_err(|_| {
            bad(
                "name",
                "is empty, too long or has a character a name must not have",
            )
        })?;
        let source = given(&got, "source")
            .ok_or_else(|| bad("source", "is missing"))
            .and_then(|t| SourceName::parse(t).map_err(|_| bad("source", "is no source name")))?;
        let (area, zooms) = area_of(&got, &self.limits.tiles)?;
        let region = OfflineRegion::new(RegionId::new(ObjectId::new()), name, area, zooms, source);
        if region.plan().tiles() > self.limits.regions.tiles {
            return Err(refusal_of_map(fs_map_module::Refusal::new(
                MapCode::TooManyTiles,
            )));
        }
        let held = self
            .regions
            .list(PageRequest { skip: 0, take: 1 })
            .await
            .map_err(|e| refusal_of(&e))?
            .total;
        if !self.limits.regions.regions.allows_one_more(held) {
            return Err(refusal_of_map(fs_map_module::Refusal::new(
                MapCode::TooManyRegions,
            )));
        }
        let made = self
            .regions
            .create(region)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(&made.id.to_string(), "region-created"))
    }

    /// One change of the wish or of the state: read, tell the region, keep with the revision the caller saw.
    async fn region_action(
        &self,
        c: &Invocation,
        text: &str,
        action: impl FnOnce(&mut OfflineRegion) -> fs_map_module::Verdict,
    ) -> Result<Applied, Refusal> {
        let got = only(&c.args, &ID_ARG)?;
        let id = region_target(c, got.get("id"))?;
        let seen = seen(c)?;
        let mut old = self.stored_region(&id).await?;
        yes(&action(&mut old.region))?;
        let kept = self.kept_region(&id, seen, old.region).await?;
        Ok(done(&kept.id.to_string(), text))
    }

    pub(crate) async fn region_start(&self, c: &Invocation) -> Result<Applied, Refusal> {
        self.region_action(c, "region-download-recorded", OfflineRegion::start)
            .await
    }

    pub(crate) async fn region_cancel(&self, c: &Invocation) -> Result<Applied, Refusal> {
        self.region_action(c, "region-cancelled", OfflineRegion::cancel)
            .await
    }

    pub(crate) async fn region_retry(&self, c: &Invocation) -> Result<Applied, Refusal> {
        self.region_action(c, "region-retried", OfflineRegion::retry)
            .await
    }

    pub(crate) async fn region_remove(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &ID_ARG)?;
        let id = region_target(c, got.get("id"))?;
        let seen = seen(c)?;
        let old = self.stored_region(&id).await?;
        yes(&old.region.remove())?;
        self.regions
            .delete(&id, seen)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(&id.to_string(), "region-removed"))
    }

    /// A report of the host: read the region (no revision is expected: the host never read one), tell it, keep.
    async fn region_told(
        &self,
        id: &RegionId,
        progress: &Progress,
        text: &str,
    ) -> Result<Applied, Refusal> {
        let mut old = self.stored_region(id).await?;
        yes(&old.region.told(progress))?;
        let kept = self.kept_region(id, old.revision, old.region).await?;
        Ok(done(&kept.id.to_string(), text))
    }

    pub(crate) async fn region_progress(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &PROGRESS_ARGS)?;
        no_expect(c)?;
        let id = region_target(c, got.get("id"))?;
        let progress = Progress::Advanced {
            tiles: TileCount::new(count("tiles", given(&got, "tiles"))?),
            bytes: ByteSize::new(count("bytes", given(&got, "bytes"))?),
        };
        self.region_told(&id, &progress, "region-progress").await
    }

    pub(crate) async fn region_finished(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &FINISHED_ARGS)?;
        no_expect(c)?;
        let id = region_target(c, got.get("id"))?;
        let field = |name: &str| given(&got, name).ok_or_else(|| bad(name, "is missing"));
        let file = file_ref_of(
            field("file.iri")?,
            field("file.sha256")?,
            field("file.media-type")?,
        )
        .map_err(|_| {
            bad(
                "file",
                "is no kept file (a reference, 64 hexadecimal digits and a media type)",
            )
        })?;
        let bytes = ByteSize::new(count("bytes", given(&got, "bytes"))?);
        // The region first: another person's region and an unknown id answer alike, before anything is asked of the files.
        self.stored_region(&id).await?;
        // The file must be there and be the owner's; "not there" and "not yours" are one answer.
        let stat = self
            .files
            .stat_by_ref(&file)
            .await
            .map_err(|e| refusal_of(&e))?;
        if stat.is_none_or(|s| s.owner != self.owner) {
            return Err(refusal_of_map(fs_map_module::Refusal::new(
                MapCode::NoSuchFile,
            )));
        }
        self.region_told(&id, &Progress::Finished { file, bytes }, "region-finished")
            .await
    }

    pub(crate) async fn region_failed(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &FAILED_ARGS)?;
        no_expect(c)?;
        let id = region_target(c, got.get("id"))?;
        let code = tile_code_named(given(&got, "code").ok_or_else(|| bad("code", "is missing"))?)
            .ok_or_else(|| bad("code", "is no code of the tile libraries"))?;
        self.region_told(&id, &Progress::Failed { code }, "region-failed")
            .await
    }
}
