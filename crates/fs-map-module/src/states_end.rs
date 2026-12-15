//! The two states a region ends in: failed (with the code as told) and cancelled.
//!
//! Pattern: State - two more objects behind `RegionState`; each one says what it allows.

use fs_kernel_decision::Ruling;
use fs_kernel_types::coded::ErrorCode as _;
use fs_tiles::TileCode;

use crate::states::{becomes, closed, forbids};
use crate::{
    FieldName, FieldValue, Planned, Progress, RegionState, StateName, StateRecord, Verdict,
    region_state::Next,
};

const FAILED: StateName = StateName::fixed("region.failed");
const CANCELLED: StateName = StateName::fixed("region.cancelled");

/// Pattern: State - the host said no or broke; it holds the code as told (terms, too many tiles ...). The module repeats no
/// terms, zoom or count rule.
#[derive(Clone, Copy, Debug)]
pub struct Failed {
    code: TileCode,
}

impl Failed {
    /// Failed with `code`.
    #[must_use]
    pub const fn new(code: TileCode) -> Self {
        Self { code }
    }

    /// What went wrong.
    #[must_use]
    pub const fn code(&self) -> TileCode {
        self.code
    }
}

/// Pattern: State - stopped on request, or a download that ended with the host (`Downloading` becomes this at the next start).
/// It can be run again (`retry`); it takes no report of the host.
#[derive(Clone, Copy, Debug)]
pub struct Cancelled;

impl RegionState for Failed {
    fn name(&self) -> StateName {
        FAILED
    }

    fn to_as2(&self) -> StateRecord {
        StateRecord::new(FAILED).with(
            FieldName::fixed("code"),
            FieldValue::Text(self.code.as_str().to_owned()),
        )
    }

    fn cancel(&self) -> Next {
        Ruling::No(forbids())
    }

    fn start(&self) -> Next {
        Ruling::No(forbids())
    }

    /// The order is run again from the start (no resume).
    fn retry(&self) -> Next {
        becomes(Planned)
    }

    fn remove(&self) -> Verdict {
        Ruling::Yes(())
    }

    /// A repeated `failed` with the SAME code answers the same; everything else does not fit: a failed region is final until
    /// it is retried.
    fn told(&self, progress: &Progress) -> Next {
        match progress {
            Progress::Failed { code } if *code == self.code => becomes(*self),
            _ => closed(progress),
        }
    }
}

impl RegionState for Cancelled {
    fn name(&self) -> StateName {
        CANCELLED
    }

    fn to_as2(&self) -> StateRecord {
        StateRecord::new(CANCELLED)
    }

    fn cancel(&self) -> Next {
        Ruling::No(forbids())
    }

    fn start(&self) -> Next {
        Ruling::No(forbids())
    }

    /// A cancel is not a delete: the order can be run again from the start (no resume).
    fn retry(&self) -> Next {
        becomes(Planned)
    }

    /// The only thing left to do with a cancelled region.
    fn remove(&self) -> Verdict {
        Ruling::Yes(())
    }

    fn told(&self, progress: &Progress) -> Next {
        closed(progress)
    }
}
