//! The stored form of a state of a region.
//!
//! Pattern: Memento - a state writes itself into its name and flat named fields and is rebuilt from them by the registry of
//! readers by state name (the same shape as a layer record); the store turns the record into the AS2 content of the region.

use crate::{FieldName, FieldValue, StateName};

/// Pattern: Memento - the record a state writes itself into: its name and its named fields, in the order written.
#[derive(Clone, Debug, PartialEq)]
pub struct StateRecord {
    name: StateName,
    fields: Vec<(FieldName, FieldValue)>,
}

impl StateRecord {
    /// A record of the state `name` without fields.
    #[must_use]
    pub const fn new(name: StateName) -> Self {
        Self {
            name,
            fields: Vec::new(),
        }
    }

    /// The record with the field `name` added.
    #[must_use]
    pub fn with(mut self, name: FieldName, value: FieldValue) -> Self {
        self.fields.push((name, value));
        self
    }

    /// The state name: the key of the registry that rebuilds the state.
    #[must_use]
    pub const fn name(&self) -> &StateName {
        &self.name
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
