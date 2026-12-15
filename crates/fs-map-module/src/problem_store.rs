//! Why the store refuses a call.
//!
//! Pattern: Value Object (a closed set of refusals). No refusal carries a coordinate, a start view or a name of a map: a
//! refusal of a store says WHAT went wrong, never what the map holds.

use std::fmt;

use fs_kernel_types::Revision;

/// A call the store does not carry out.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreProblem {
    /// No map of the caller has this id. The same answer for an id that does not exist and for the map of ANOTHER person: the
    /// store never tells which of the two it is (no oracle for the existence of someone else's map).
    NotFound,
    /// The replace named a revision that is no longer the current one: nothing was changed (a 409).
    Conflict {
        /// The revision the map has now.
        current: Revision,
    },
    /// The map is bigger than the record limit allows: nothing was kept.
    TooLarge,
    /// A stored record that this module cannot read back (damaged, or of an unknown kind of layer).
    Damaged,
    /// The store itself failed (its backend); nothing was changed. The text says why, for the log (never a map's content).
    Unavailable(String),
}

impl fmt::Display for StoreProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("no such map"),
            Self::Conflict { current } => {
                write!(f, "the map is at revision {} now", current.0)
            }
            Self::TooLarge => f.write_str("the map is bigger than a map may be"),
            Self::Damaged => f.write_str("the stored map cannot be read"),
            Self::Unavailable(why) => write!(f, "the store failed: {why}"),
        }
    }
}

impl std::error::Error for StoreProblem {}
