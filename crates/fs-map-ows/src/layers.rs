//! The features of a context: one tiles layer each.
//!
//! Pattern: Builder step - turns the foreign feature list into our layers once, at the edge.
use std::collections::HashSet;

use fs_kernel_types::ObjectId;
use fs_map_module::{LayerId, LayerRef, SourceName, TilesLayer, Visibility};
use serde_json::Value;

use crate::fields::{Obj, array, object, only, text};
use crate::source::named;
use crate::{EnabledSources, OwsCode, OwsLimits, OwsRefusal, SkipCode, Skipped};

/// The layers that were taken and the ones left out.
pub(crate) struct Layers {
    pub(crate) taken: Vec<LayerRef>,
    pub(crate) skipped: Vec<Skipped>,
}

fn refuse(code: OwsCode) -> OwsRefusal {
    OwsRefusal::new(code)
}

/// The layer names of the file are only checked (no control character, 1 to 128 characters, none twice); our layers get
/// fresh ids.
fn check_name(feature: &Obj, seen: &mut HashSet<String>) -> Result<(), OwsRefusal> {
    let name = text(feature, "id")?.ok_or_else(|| refuse(OwsCode::BadShape))?;
    if name.is_empty() || name.chars().count() > 128 || name.chars().any(char::is_control) {
        return Err(refuse(OwsCode::BadName));
    }
    if seen.insert(name.to_owned()) {
        Ok(())
    } else {
        Err(refuse(OwsCode::DuplicateLayerName))
    }
}

/// The first source reference of the offerings of a feature: `Ok(None)` when there is none.
fn first_href(properties: &Obj) -> Result<Option<&str>, OwsRefusal> {
    let mut found = None;
    for offering in array(properties, "offerings")?.unwrap_or_default() {
        let offering = object(offering)?;
        only(offering, &["code", "operations"])?;
        text(offering, "code")?;
        for operation in array(offering, "operations")?.unwrap_or_default() {
            let operation = object(operation)?;
            only(operation, &["code", "method", "type", "href"])?;
            for key in ["code", "method", "type"] {
                text(operation, key)?;
            }
            let href = text(operation, "href")?;
            found = found.or(href);
        }
    }
    Ok(found)
}

/// Reads `features`.
///
/// # Errors
/// A code of [`OwsCode`] for the first fault of the file.
pub(crate) fn read(
    features: &[Value],
    limits: &OwsLimits,
    enabled: &dyn EnabledSources,
) -> Result<Layers, OwsRefusal> {
    if features.len() > limits.layers() {
        return Err(refuse(OwsCode::TooManyLayers));
    }
    let (mut seen, mut sources) = (HashSet::new(), HashSet::<SourceName>::new());
    let mut layers = Layers {
        taken: Vec::new(),
        skipped: Vec::new(),
    };
    for (position, feature) in features.iter().enumerate() {
        let feature = object(feature)?;
        only(feature, &["type", "id", "geometry", "properties"])?;
        if text(feature, "type")? != Some("Feature")
            || feature.get("geometry").is_some_and(|g| !g.is_null())
        {
            return Err(refuse(OwsCode::BadShape));
        }
        check_name(feature, &mut seen)?;
        let properties = object(
            feature
                .get("properties")
                .ok_or_else(|| refuse(OwsCode::BadShape))?,
        )?;
        only(properties, &["title", "updated", "active", "offerings"])?;
        text(properties, "title")?;
        text(properties, "updated")?;
        let visibility = match properties.get("active") {
            None | Some(Value::Bool(true)) => Visibility::Shown,
            Some(Value::Bool(false)) => Visibility::Hidden,
            Some(_) => return Err(refuse(OwsCode::BadShape)),
        };
        let skip = |code| Skipped { position, code };
        let Some(source) = first_href(properties)?.and_then(named) else {
            layers.skipped.push(skip(SkipCode::NoSourceName));
            continue;
        };
        if !enabled.is_enabled(&source) {
            layers.skipped.push(skip(SkipCode::SourceNotEnabled));
            continue;
        }
        if !sources.insert(source.clone()) {
            return Err(refuse(OwsCode::DuplicateSource));
        }
        let id = LayerId::new(ObjectId::new());
        layers
            .taken
            .push(LayerRef::new(id, Box::new(TilesLayer::new(source))).with_visibility(visibility));
    }
    Ok(layers)
}
