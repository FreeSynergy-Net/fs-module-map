//! The seven commands of the module: `map.list`, `map.get`, `map.create`, `map.update`, `layer.add`, `layer.remove`, `layer.move`.
//!
//! Pattern: Command (one method per command over the port `Maps`) - the text values of the wire checked into the values of the module
//! once (`MapName`, `StartView`, `LayerRecord`), a failure of the port or of the map as a `Refusal`. The actor is the connection, never
//! an argument; whether the caller may is asked by `Guarded` (the rules of the owner) before `apply`. A layer is built from its kind
//! name by the registry of kinds: no command knows a kind.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_interfaces::object::ProfileRef;
use fs_kernel_decision::Ruling;
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{GeoPoint, ObjectId, Revision};
use fs_map_module::{
    FieldName, FieldValue, LayerId, LayerKind, LayerRecord, Map, MapId, MapName, Maps, PageRequest,
    StartView, StoredMap, StyleName, Verdict,
};
use fs_tiles::Zoom;

use crate::args::{
    ADD_HEAD, CREATE_ARGS, GET_ARGS, LIST_ARGS, MOVE_ARGS, REMOVE_ARGS, UPDATE_ARGS, bad, collect,
    layer_of, number, only, target,
};
use crate::core::MapCore;
use crate::errors::{refusal_of, refusal_of_map};
use crate::forms::refuse;
use crate::revision::revision_of;

pub(crate) fn done(record: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    record.clone_into(&mut done.record);
    text.clone_into(&mut done.text);
    done
}

pub(crate) fn set_only(c: &Invocation) -> Result<(), Refusal> {
    if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
        return Err(bad(&c.command, "is about the set: `record` must be empty"));
    }
    Ok(())
}

pub(crate) fn no_expect(c: &Invocation) -> Result<(), Refusal> {
    if c.expect.is_some() {
        return Err(refuse(
            kinds::UNSUPPORTED,
            format!(
                "{} has no compare-and-set: `expect` is not taken",
                c.command
            ),
        ));
    }
    Ok(())
}

/// The revision the caller saw, from `expect`.
pub(crate) fn seen(c: &Invocation) -> Result<Revision, Refusal> {
    c.expected_revision()
        .as_ref()
        .and_then(revision_of)
        .ok_or_else(|| {
            refuse(
                kinds::BAD_ARGUMENTS,
                format!(
                    "{} needs the revision the caller saw in `expect`",
                    c.command
                ),
            )
        })
}

/// The map's own yes, or its no as the refusal of the contract; nothing and not-yet are a refusal that says nothing of the map.
pub(crate) fn yes(verdict: &Verdict) -> Result<(), Refusal> {
    match verdict {
        Ruling::Yes(()) => Ok(()),
        Ruling::No(why) => Err(refusal_of_map(*why)),
        _ => Err(refuse(kinds::REJECTED, "the map cannot take this now")),
    }
}

/// The text of `key`, if it was given and is not blank.
pub(crate) fn given<'a>(
    got: &'a std::collections::BTreeMap<String, String>,
    key: &str,
) -> Option<&'a str> {
    got.get(key).map(|t| t.trim()).filter(|t| !t.is_empty())
}

fn style_of(
    got: &std::collections::BTreeMap<String, String>,
) -> Result<Option<StyleName>, Refusal> {
    given(got, "style")
        .map(|t| StyleName::parse(t).map_err(|_| bad("style", "is no style name")))
        .transpose()
}

fn sharing_of(
    got: &std::collections::BTreeMap<String, String>,
) -> Result<Option<ProfileRef>, Refusal> {
    given(got, "sharing")
        .map(|t| ProfileRef::named(t).map_err(|_| bad("sharing", "is no profile name")))
        .transpose()
}

impl<D: Maps + 'static> MapCore<D> {
    /// The view the arguments say; a part left out is taken from `old` (a new map has none, so all three must be there).
    fn view(
        &self,
        got: &std::collections::BTreeMap<String, String>,
        old: Option<StartView>,
    ) -> Result<Option<StartView>, Refusal> {
        // A coordinate that is named but empty is a refusal, never "left as it was" (only a coordinate not named stays).
        for field in ["lat", "lon"] {
            if got.contains_key(field) && given(got, field).is_none() {
                return Err(bad(field, "is missing"));
            }
        }
        let (lat, lon, zoom) = (given(got, "lat"), given(got, "lon"), given(got, "zoom"));
        if old.is_some() && lat.is_none() && lon.is_none() && zoom.is_none() {
            return Ok(None);
        }
        let from = |text: Option<&str>, field: &str, old: Option<f64>| match (text, old) {
            (Some(t), _) => number(field, t),
            (None, Some(n)) => Ok(n),
            (None, None) => Err(bad(field, "is missing")),
        };
        let lat = from(lat, "lat", old.map(|v| v.centre().lat()))?;
        let lon = from(lon, "lon", old.map(|v| v.centre().lon()))?;
        let centre = GeoPoint::new(lat, lon, None, None)
            .map_err(|_| bad("lat/lon", "is no point on the earth"))?;
        let level = match (zoom, old) {
            (Some(t), _) => t
                .parse::<u8>()
                .map_err(|_| bad("zoom", "is a whole number"))?,
            (None, Some(v)) => v.zoom().level(),
            (None, None) => return Err(bad("zoom", "is missing")),
        };
        let zoom =
            Zoom::new(level, &self.limits.tiles).map_err(|_| bad("zoom", "is out of range"))?;
        Ok(Some(StartView::new(centre, zoom)))
    }

    async fn stored(&self, id: &MapId) -> Result<StoredMap, Refusal> {
        self.maps.get(id).await.map_err(|e| refusal_of(&e))
    }

    async fn kept(&self, id: &MapId, seen: Revision, map: Map) -> Result<StoredMap, Refusal> {
        self.maps
            .replace(id, seen, map)
            .await
            .map_err(|e| refusal_of(&e))
    }

    pub(crate) async fn list(&self, c: &Invocation) -> Result<Applied, Refusal> {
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
            .maps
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
                "map-list:{}{}",
                page.items.len(),
                if more { ":more" } else { "" }
            ),
        ))
    }

    pub(crate) async fn get(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &GET_ARGS)?;
        no_expect(c)?;
        let id = target(c, got.get("id"))?;
        let found = self.stored(&id).await?;
        Ok(done(&found.id.to_string(), "map-found"))
    }

    pub(crate) async fn create(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &CREATE_ARGS)?;
        set_only(c)?;
        no_expect(c)?;
        let name = MapName::new(got.get("name").map_or("", |n| n.trim()))
            .map_err(|_| bad("name", "is empty, too long or has a control character"))?;
        let start = self
            .view(&got, None)?
            .ok_or_else(|| bad("lat", "is missing"))?;
        let style = style_of(&got)?.unwrap_or_else(|| self.limits.style.clone());
        let sharing = sharing_of(&got)?.unwrap_or_else(|| self.limits.sharing.clone());
        let map = Map::new(name, start, style, sharing).with_limit(self.limits.maps.layers);
        let made = self.maps.create(map).await.map_err(|e| refusal_of(&e))?;
        Ok(done(&made.id.to_string(), "map-created"))
    }

    pub(crate) async fn update(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &UPDATE_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = seen(c)?;
        let mut old = self.stored(&id).await?;
        if let Some(name) = given(&got, "name") {
            old.map.rename(
                MapName::new(name)
                    .map_err(|_| bad("name", "is empty, too long or has a control character"))?,
            );
        }
        if let Some(start) = self.view(&got, Some(old.map.start()))? {
            old.map.restart(start);
        }
        if let Some(style) = style_of(&got)? {
            old.map.restyle(style);
        }
        if let Some(sharing) = sharing_of(&got)? {
            old.map.reshare(sharing);
        }
        let kept = self.kept(&id, seen, old.map).await?;
        Ok(done(&kept.id.to_string(), "map-updated"))
    }

    pub(crate) async fn layer_add(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(
            &c.args,
            |p| ADD_HEAD.contains(&p) || FieldName::parse(p).is_ok(),
            "id, kind and the fields of the kind",
        )?;
        let id = target(c, got.get("id"))?;
        let seen = seen(c)?;
        let kind = given(&got, "kind")
            .ok_or_else(|| bad("kind", "is missing"))
            .and_then(|k| LayerKind::parse(k).map_err(|_| bad("kind", "is no kind name")))?;
        let mut record = LayerRecord::new(kind);
        for (path, text) in &got {
            if !ADD_HEAD.contains(&path.as_str()) && !text.trim().is_empty() {
                let field = FieldName::parse(path).map_err(|_| bad(path, "is no field name"))?;
                record = record.with(field, FieldValue::Text(text.trim().to_owned()));
            }
        }
        let layer = self.kinds.from_as2(&record).map_err(refusal_of_map)?;
        let layer_id = LayerId::new(ObjectId::new());
        let mut old = self.stored(&id).await?;
        yes(&old.map.add_layer(layer_id, layer))?;
        let kept = self.kept(&id, seen, old.map).await?;
        Ok(done(
            &kept.id.to_string(),
            &format!("layer-added:{layer_id}"),
        ))
    }

    pub(crate) async fn layer_remove(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &REMOVE_ARGS)?;
        let id = target(c, got.get("id"))?;
        let layer = layer_of(got.get("layer"))?;
        let seen = seen(c)?;
        let mut old = self.stored(&id).await?;
        yes(&old.map.remove_layer(layer))?;
        let kept = self.kept(&id, seen, old.map).await?;
        Ok(done(&kept.id.to_string(), "layer-removed"))
    }

    pub(crate) async fn layer_move(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &MOVE_ARGS)?;
        let id = target(c, got.get("id"))?;
        let layer = layer_of(got.get("layer"))?;
        let position = given(&got, "position")
            .ok_or_else(|| bad("position", "is missing"))?
            .parse::<usize>()
            .map_err(|_| bad("position", "is a whole number"))?;
        let seen = seen(c)?;
        let mut old = self.stored(&id).await?;
        yes(&old.map.move_layer(layer, position))?;
        let kept = self.kept(&id, seen, old.map).await?;
        Ok(done(&kept.id.to_string(), "layer-moved"))
    }
}
