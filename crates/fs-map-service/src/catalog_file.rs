//! The type catalog of the module as a file: `catalog/types.bin` (ADR 0087 section 4).
//!
//! Pattern: Registry + Published Language - the catalog (`TypeRegistry`: the map, its two kinds of layer and the offline region)
//! leaves the module only in the wire form of `types.capnp`; writing and reading the file is `fs-types` itself (defined once), the
//! module only says which types it owns. The bytes are canonical, so the same catalog is always the same file.

use fs_types::TypeRegistry;

use crate::describe::{MapType, PlacesLayerType, RegionType, TilesLayerType};

/// The catalog this module describes: the map, its two kinds of layer and the offline region.
///
/// # Panics
/// Never in practice: the descriptions of the module validate (a test holds it).
#[must_use]
pub fn type_registry() -> TypeRegistry {
    let mut registry = TypeRegistry::new();
    registry
        .register::<MapType>()
        .and_then(|r| r.register::<TilesLayerType>())
        .and_then(|r| r.register::<PlacesLayerType>())
        .and_then(|r| r.register::<RegionType>())
        .expect("the descriptions of the map module validate");
    registry
}

/// The bytes of `catalog/types.bin`: the answer of `TypeCatalog.describe` of this module, canonical, as one framed message.
#[must_use]
pub fn type_catalog_bytes() -> Vec<u8> {
    type_registry().catalog_file()
}

/// The catalog a file of this form says (every description validated).
///
/// # Errors
/// A damaged or too large message, or a description that does not validate.
pub fn read_type_catalog(bytes: &[u8]) -> capnp::Result<TypeRegistry> {
    TypeRegistry::from_catalog_file(bytes)
}
