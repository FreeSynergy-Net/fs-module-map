//! The layer kinds the module can read back.
//!
//! Pattern: Registry - the reader of every kind of layer, by the kind name; filled by the composition root. A new kind is one
//! reader plus one `register` call.

use fs_kernel_registry::{Keyed, Refused, Registry};

use fs_kernel_types::contract_name::CheckedName;

use crate::{Layer, LayerRecord, MapCode, PlacesLayerReader, Refusal, TilesLayerReader};

/// Pattern: Strategy in a Registry - rebuilds the layers of ONE kind from their stored form. Its [`Keyed::key`] is the kind name.
pub trait LayerReader: Keyed + Send + Sync {
    /// The layer the `record` of this kind describes.
    ///
    /// # Errors
    /// `bad-record`: a field is missing or has the wrong shape.
    fn read(&self, record: &LayerRecord) -> Result<Box<dyn Layer>, Refusal>;
}

/// Pattern: Registry - the readers by kind name; `from_as2` is the only way back from a record to a layer.
pub struct LayerKinds {
    readers: Registry<dyn LayerReader>,
}

impl LayerKinds {
    /// The kinds of this crate (`layer.tiles`, `layer.places`).
    ///
    /// # Panics
    /// Never: the two kind names differ (a test builds it).
    #[must_use]
    pub fn standard() -> Self {
        let mut kinds = Self::new();
        for reader in [
            Box::new(TilesLayerReader) as Box<dyn LayerReader>,
            Box::new(PlacesLayerReader),
        ] {
            // The two keys are different constants of this crate; a clash would be a bug found by the first test.
            kinds
                .register(reader)
                .expect("the standard kinds have different names");
        }
        kinds
    }

    /// No kind at all; the composition root adds the readers it wants.
    #[must_use]
    pub fn new() -> Self {
        Self {
            readers: Registry::new(),
        }
    }

    /// Adds the reader of one more kind.
    ///
    /// # Errors
    /// [`Refused`]: the kind name is in use; nothing changed.
    pub fn register(&mut self, reader: Box<dyn LayerReader>) -> Result<&mut Self, Refused> {
        self.readers.register(reader)?;
        Ok(self)
    }

    /// The layer a stored `record` describes, found by its kind name.
    ///
    /// # Errors
    /// `unknown-kind`: no reader for the kind; `bad-record`: the reader refuses the fields.
    pub fn from_as2(&self, record: &LayerRecord) -> Result<Box<dyn Layer>, Refusal> {
        self.readers
            .get(record.kind().as_str())
            .ok_or_else(|| Refusal::new(MapCode::UnknownKind))?
            .read(record)
    }
}

impl Default for LayerKinds {
    /// No kind at all, like [`LayerKinds::new`].
    fn default() -> Self {
        Self::new()
    }
}
