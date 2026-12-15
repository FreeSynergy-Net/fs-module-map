//! The one question this module asks storage.
//!
//! Pattern: Adapter (port) - the consumer's side of the storage contract: "what is the stored file behind this `FileRef`?".
//! Deviation: it mirrors a method that `fs-kernel-storage` does not have yet, so it is a private seam of this module.

use async_trait::async_trait;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;

/// Pattern: Value Object (Null answer) - there is no such stored file FOR THE CALLER. The same answer for a file that does not
/// exist and for one that belongs to someone else: no oracle for the existence of another person's file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotFound;

/// Pattern: Adapter - temporary mirror of the additive method `stat_by_ref(&FileRef)` to be added to `fs-kernel-storage`
/// (card); deleted when it lands; NOT a new shared port. The caller's rights apply: an implementation acts for ONE person.
#[async_trait]
pub trait StatByRef: Send + Sync {
    /// The entry (media type, size, owner, file reference) of the stored file `file` of the caller.
    ///
    /// # Errors
    /// [`NotFound`], alike for a file of someone else and for one that is not there.
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Entry, NotFound>;
}

/// Pattern: Null Object - a files store that has nothing: every file is not found, so no region can be finished until the real
/// adapter is wired in (card).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFiles;

#[async_trait]
impl StatByRef for NoFiles {
    async fn stat_by_ref(&self, _file: &FileRef) -> Result<Entry, NotFound> {
        Err(NotFound)
    }
}
