//! The stored form of a layer.
//!
//! Pattern: Memento - a layer writes itself into a flat record of named fields and is rebuilt from it; the store (MP-1c)
//! turns the record into an ActivityStreams 2 object. Primitives live only here, at the outer edge.

use std::borrow::Cow;
use std::fmt;

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::LayerKind;
use crate::name_form::dotted;

/// Pattern: Value Object - the name of one field of a layer record (`source`, `area.west`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FieldName(Cow<'static, str>);

impl FieldName {
    /// The constant `word`; a bad form does not compile in a `const` item.
    ///
    /// # Panics
    /// `word` does not have the form.
    #[must_use]
    pub const fn fixed(word: &'static str) -> Self {
        assert!(dotted(word).is_ok(), "not a dotted lower-case word");
        Self(Cow::Borrowed(word))
    }
}

impl CheckedName for FieldName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        dotted(text)?;
        Ok(Self(Cow::Owned(text.to_owned())))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for FieldName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A value at the edge of the record: text or a number. Whoever reads it turns it into an object at once.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FieldValue {
    /// A text (a name as written).
    Text(String),
    /// A number (an edge of an area).
    Number(f64),
}

/// Pattern: Memento - the record a layer writes itself into: its kind and its named fields, in the order written.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerRecord {
    kind: LayerKind,
    fields: Vec<(FieldName, FieldValue)>,
}

impl LayerRecord {
    /// An empty record of `kind`.
    #[must_use]
    pub const fn new(kind: LayerKind) -> Self {
        Self {
            kind,
            fields: Vec::new(),
        }
    }

    /// The record with the field `name` added.
    #[must_use]
    pub fn with(mut self, name: FieldName, value: FieldValue) -> Self {
        self.fields.push((name, value));
        self
    }

    /// The kind: the key of the registry that rebuilds the layer.
    #[must_use]
    pub const fn kind(&self) -> &LayerKind {
        &self.kind
    }

    /// The first field called `name`.
    #[must_use]
    pub fn get(&self, name: &FieldName) -> Option<&FieldValue> {
        self.fields.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    /// All fields, in the order written.
    #[must_use]
    pub fn fields(&self) -> &[(FieldName, FieldValue)] {
        &self.fields
    }
}
