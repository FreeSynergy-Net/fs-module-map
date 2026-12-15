//! What a region order allows now.
//!
//! Pattern: State - each state of an offline region is one object; it says what it allows and what it becomes.

use std::fmt::Debug;

use fs_kernel_decision::Ruling;

use crate::{Progress, Refusal, StateName, Verdict};

/// Pattern: State - the state a region becomes (yes carries it), or the refusal, or what is missing.
pub type Next = Ruling<Box<dyn RegionState>, Refusal>;

/// Pattern: State - what a region order allows now: each state is one object (Planned, Downloading, Ready, Failed,
/// Cancelled); a new state is a new object and the others stay untouched.
///
/// Deviation from the cut (6.3): `cancel`, `retry` and the host's report answer with the NEXT state instead of a bare
/// verdict, so the knowledge "what follows" stays in the state and the region only tells (Tell, don't ask). `remove` ends the
/// record and has no next state, so it stays a verdict.
pub trait RegionState: Debug + Send + Sync {
    /// The name of this state: the key of its text object, never a string compare.
    fn name(&self) -> StateName;

    /// The wish to stop the download.
    fn cancel(&self) -> Next;

    /// The wish to run the order again (no resume).
    fn retry(&self) -> Next;

    /// The wish to delete the record (and so the package it points to).
    fn remove(&self) -> Verdict;

    /// The host's report: what this state becomes, or no when the report does not fit it.
    fn told(&self, progress: &Progress) -> Next;
}
