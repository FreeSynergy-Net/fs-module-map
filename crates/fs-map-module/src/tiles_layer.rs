//! The layer of map tiles.
//!
//! Pattern: Strategy (a kind of `Layer`) - names the tile source to draw; holds no tile.

use fs_kernel_registry::Keyed;
use fs_types::contract_name::CheckedName;

use crate::{Layer, LayerKind, LayerReader, LayerRecord, Map, Refusal, SourceName, Verdict};

/// The kind name of [`TilesLayer`].
static KIND: LayerKind = LayerKind::fixed("layer.tiles");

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

    fn check(&self, _map: &Map) -> Verdict {
        todo!("MP-1b: no second tiles layer of the same source in the map")
    }

    fn to_as2(&self) -> LayerRecord {
        todo!("MP-1b: kind and the field `source`")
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
    fn read(&self, _record: &LayerRecord) -> Result<Box<dyn Layer>, Refusal> {
        todo!("MP-1b: the field `source` as a SourceName")
    }
}
