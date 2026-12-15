//! What a region order allows now.
//!
//! Pattern: State - each state of an offline region is one object; it says what it allows and what it becomes.

use std::fmt::Debug;

use fs_kernel_decision::Ruling;

use crate::{Progress, Refusal, StateName, StateRecord, Verdict};

/// Pattern: State - the state a region becomes (yes carries it), or the refusal, or what is missing.
pub type Next = Ruling<Box<dyn RegionState>, Refusal>;

/// Pattern: State - what a region order allows now: each state is one object (Planned, Downloading, Ready, Failed,
/// Cancelled); a new state is a new object and the others stay untouched. Deviation: `cancel`, `retry` and `told` answer with
/// the NEXT state (`Next`) instead of a bare `Verdict` (cut 6.3), and "not now" is `Ruling::NotYet`, not a code.
///
/// Why: the answer is the next state, so the knowledge "what follows" stays in the state and the region only tells (Tell, don't ask). `remove` ends the
/// record and has no next state, so it stays a verdict.
pub trait RegionState: Debug + Send + Sync {
    /// The name of this state: the key of its text object, never a string compare.
    fn name(&self) -> StateName;

    /// Writes itself into its stored form; [`StateKinds::from_as2`](crate::StateKinds::from_as2) rebuilds it.
    fn to_as2(&self) -> StateRecord;

    /// The wish to run the order (the host then runs it and tells the state): only a planned region starts.
    fn start(&self) -> Next;

    /// The wish to stop the download.
    fn cancel(&self) -> Next;

    /// The wish to run the order again (no resume).
    fn retry(&self) -> Next;

    /// The wish to delete the record (and so the package it points to).
    fn remove(&self) -> Verdict;

    /// The host's report: what this state becomes, or no when the report does not fit it.
    fn told(&self, progress: &Progress) -> Next;
}
