//! The checked names and ids of this crate.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - each name is checked once, at the edge, and is an object
//! from there on; they differ only in what they name. The form stands once in `name_form`, the shape once in the macro here.

use std::borrow::Cow;
use std::fmt;

use fs_types::contract_name::CheckedName;
use fs_types::{ObjectId, TypeProblem};

use crate::name_form::dotted;

macro_rules! dotted_name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(Cow<'static, str>);

        impl $name {
            /// The constant `word`, for `const` items: a bad form does not compile.
            ///
            /// # Panics
            /// `word` does not have the form; in a `const` item that is a compile error.
            #[must_use]
            pub const fn fixed(word: &'static str) -> Self {
                assert!(dotted(word).is_ok(), "not a dotted lower-case word");
                Self(Cow::Borrowed(word))
            }
        }

        impl CheckedName for $name {
            fn parse(text: &str) -> Result<Self, TypeProblem> {
                dotted(text)?;
                Ok(Self(Cow::Owned(text.to_owned())))
            }

            fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

dotted_name! {
    /// Pattern: Value Object - the NAME of a kind of layer (`layer.tiles`, `layer.places`): the key of the registry of
    /// readers here and of the registry of drawers in the component. Never a string compare in the module.
    LayerKind
}
dotted_name! {
    /// Pattern: Value Object - the name of a state of an offline region (`region.planned` ...), the key of its text object.
    StateName
}
dotted_name! {
    /// Pattern: Value Object - the ONE name of a tile source in the source list of the host (a settings key). It only names;
    /// that the source exists is never claimed here. Home by decision: `fs-tiles` (card); defined here until it is there.
    SourceName
}
dotted_name! {
    /// Pattern: Value Object - the name of a map style in the style catalog (`style.map.default`); never an inline style.
    StyleName
}
dotted_name! {
    /// Pattern: Value Object - the name of the rights profile that says who may see a map (data, never a flag).
    SharingProfile
}
dotted_name! {
    /// Pattern: Value Object - the name of a group, as a stored query names it. Home: the groups module (card).
    GroupName
}
dotted_name! {
    /// Pattern: Value Object - the name of a kind of place, as a stored query names it. Home: the place module (card).
    PlaceKindName
}
dotted_name! {
    /// Pattern: Value Object - the name under which the host keeps the finished package of a region on the person's own seat
    /// (what a `Ready` region points to). The file itself and its place are the host's, never this module's.
    PackageName
}

macro_rules! object_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(ObjectId);

        impl $name {
            /// The id of the object `id`.
            #[must_use]
            pub const fn new(id: ObjectId) -> Self {
                Self(id)
            }

            /// The object id, for the store.
            #[must_use]
            pub const fn object(self) -> ObjectId {
                self.0
            }
        }
    };
}

object_id! {
    /// Pattern: Value Object - the id of one layer inside a map.
    LayerId
}
object_id! {
    /// Pattern: Value Object - the id of one offline region record.
    RegionId
}
