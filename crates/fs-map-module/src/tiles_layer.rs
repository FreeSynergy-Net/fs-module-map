//! The layer of map tiles.
//!
//! Pattern: Strategy (a kind of `Layer`) - names the tile source to draw; holds no tile.

use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::CheckedName;

use crate::repeated::not_repeated;
use crate::{
    FieldName, FieldValue, Layer, LayerKind, LayerReader, LayerRecord, Map, MapCode, Refusal,
    SourceName, Verdict,
};

/// The kind name of [`TilesLayer`].
static KIND: LayerKind = LayerKind::fixed("layer.tiles");

static SOURCE: FieldName = FieldName::fixed("source");

/// Pattern: Strategy - a layer of tiles from one source of the host's source list, named by [`SourceName`].
#[derive(Clone, Debug)]
pub struct TilesLayer {
    source: SourceName,
}

impl TilesLayer {
    /// A tiles layer of `source`.
    #[must_use]
    pub const fn new(source: SourceName) -> Self {
        Self { source }
    }

    /// The source it draws from.
    #[must_use]
    pub const fn source(&self) -> &SourceName {
        &self.source
    }
}

impl Layer for TilesLayer {
    fn kind(&self) -> LayerKind {
        KIND.clone()
    }

    /// Only what this module owns: the source name is well-formed by its type, and the map has no tiles layer of the same
    /// source yet. That the source exists is never claimed (it is shown at draw time).
    fn check(&self, map: &Map) -> Verdict {
        not_repeated(self, map)
    }

    fn to_as2(&self) -> LayerRecord {
        LayerRecord::new(KIND.clone()).with(
            SOURCE.clone(),
            FieldValue::Text(self.source.as_str().to_owned()),
        )
    }
}

/// Pattern: Strategy in a Registry - reads `layer.tiles` records.
#[derive(Clone, Copy, Debug)]
pub struct TilesLayerReader;

impl Keyed for TilesLayerReader {
    fn key(&self) -> &str {
        KIND.as_str()
    }
}

impl LayerReader for TilesLayerReader {
    fn read(&self, record: &LayerRecord) -> Result<Box<dyn Layer>, Refusal> {
        let bad = || Refusal::new(MapCode::BadRecord);
        let Some(FieldValue::Text(text)) = record.get(&SOURCE) else {
            return Err(bad());
        };
        let source = SourceName::parse(text).map_err(|_| bad())?;
        Ok(Box::new(TilesLayer::new(source)))
    }
}
