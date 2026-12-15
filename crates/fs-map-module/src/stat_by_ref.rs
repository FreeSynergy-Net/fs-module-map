//! What the module may ask of the files store: whether a kept file is there and whose it is.
//!
//! Pattern: Port (a seam to a store that is not ours) - ONE method. TEMPORARY mirror of `stat_by_ref` to be added to
//! fs-kernel-storage (card); it is deleted when that lands. The same seam as the picture module. The module never reads the bytes.

use async_trait::async_trait;
use fs_kernel_types::{FileRef, PersonRef};
use fs_tiles::ByteSize;

use crate::StoreProblem;

/// Pattern: Value Object - what the files store knows about a kept file: its owner and, when it knows, its size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStat {
    /// Whose file it is.
    pub owner: PersonRef,
    /// Its size; `None` when the files store does not know it (then a reported size is accepted).
    pub bytes: Option<ByteSize>,
}

/// Pattern: Port - the one question of the module to the files store.
#[async_trait]
pub trait StatByRef: Send + Sync {
    /// The facts about `file`; `None` when the files store does not have it.
    ///
    /// # Errors
    /// [`StoreProblem::Unavailable`]: the files store failed.
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Option<FileStat>, StoreProblem>;
}

/// Pattern: Null Object - a files store that has nothing: every file is unknown, so no region can be finished until the real
/// adapter is wired in (card).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFiles;

#[async_trait]
impl StatByRef for NoFiles {
    async fn stat_by_ref(&self, _file: &FileRef) -> Result<Option<FileStat>, StoreProblem> {
        Ok(None)
    }
}
