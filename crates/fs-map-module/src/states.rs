//! The states of an offline region.
//!
//! Pattern: State - five objects behind `RegionState`; each one says what it allows. The set can grow (a paused state) without
//! touching the others.

use fs_tiles::{ByteSize, TileCount};

use fs_kernel_types::FileRef;

use fs_kernel_decision::Ruling;

use crate::state_kinds::{file_fields, number_field};
use crate::{Cancelled, Failed};
use crate::{
    MapCode, Progress, Refusal, RegionState, StateName, StateRecord, Verdict, region_state::Next,
};

macro_rules! state_name {
    ($const:ident, $word:literal) => {
        const $const: StateName = StateName::fixed($word);
    };
}

state_name!(PLANNED, "region.planned");
state_name!(DOWNLOADING, "region.downloading");
state_name!(READY, "region.ready");

/// Pattern: State - the order is written down; nothing has run. It is started by the wish (`start`), never by a host report.
#[derive(Clone, Copy, Debug)]
pub struct Planned;

/// Pattern: State - the host is downloading; it holds the last progress it was told.
#[derive(Clone, Copy, Debug)]
pub struct Downloading {
    tiles: TileCount,
    bytes: ByteSize,
}

impl Downloading {
    /// Downloading, with `tiles` written and `bytes` so far.
    #[must_use]
    pub const fn new(tiles: TileCount, bytes: ByteSize) -> Self {
        Self { tiles, bytes }
    }

    /// Tiles written so far.
    #[must_use]
    pub const fn tiles(&self) -> TileCount {
        self.tiles
    }

    /// Bytes written so far.
    #[must_use]
    pub const fn bytes(&self) -> ByteSize {
        self.bytes
    }
}

/// Pattern: State - the package is complete; it holds the kept file (a `FileRef`; the file itself is the host's).
#[derive(Clone, Debug)]
pub struct Ready {
    file: FileRef,
    bytes: ByteSize,
}

impl Ready {
    /// Ready, with the kept file `file` of `bytes`.
    #[must_use]
    pub const fn new(file: FileRef, bytes: ByteSize) -> Self {
        Self { file, bytes }
    }

    /// The kept file.
    #[must_use]
    pub const fn file(&self) -> &FileRef {
        &self.file
    }

    /// The size of the package.
    #[must_use]
    pub const fn bytes(&self) -> ByteSize {
        self.bytes
    }
}

/// The refusal "this state does not allow that".
pub(crate) fn forbids() -> Refusal {
    Refusal::new(MapCode::StateForbids)
}

/// The refusal "this report does not fit this state".
pub(crate) fn unfit() -> Refusal {
    Refusal::new(MapCode::Unfit)
}

/// The next state, as the yes of a ruling.
pub(crate) fn becomes(state: impl RegionState + 'static) -> Next {
    Ruling::Yes(Box::new(state))
}

/// What a state that no host report can move says to the report: it does not fit.
pub(crate) fn closed(progress: &Progress) -> Next {
    // A closed set of three reports; the state decides nothing by it, so one place says no.
    let _ = progress;
    Ruling::No(unfit())
}

impl RegionState for Planned {
    fn name(&self) -> StateName {
        PLANNED
    }

    fn to_as2(&self) -> StateRecord {
        StateRecord::new(PLANNED)
    }

    fn cancel(&self) -> Next {
        becomes(Cancelled)
    }

    fn retry(&self) -> Next {
        Ruling::No(forbids())
    }

    fn remove(&self) -> Verdict {
        Ruling::Yes(())
    }

    /// A host report before the order was started does not fit: progress, a finished package and a failure are only told
    /// while the region is `Downloading`.
    fn told(&self, progress: &Progress) -> Next {
        closed(progress)
    }

    /// The order is recorded as started: the host may run it and tell the state.
    fn start(&self) -> Next {
        becomes(Downloading::new(TileCount::new(0), ByteSize::new(0)))
    }
}

impl RegionState for Downloading {
    fn name(&self) -> StateName {
        DOWNLOADING
    }

    fn to_as2(&self) -> StateRecord {
        StateRecord::new(DOWNLOADING)
            .with(
                number_field("tiles", self.tiles.get()).0,
                number_field("tiles", self.tiles.get()).1,
            )
            .with(
                number_field("bytes", self.bytes.bytes()).0,
                number_field("bytes", self.bytes.bytes()).1,
            )
    }

    fn start(&self) -> Next {
        Ruling::No(forbids())
    }

    fn cancel(&self) -> Next {
        becomes(Cancelled)
    }

    fn retry(&self) -> Next {
        Ruling::No(forbids())
    }

    /// A running download is cancelled first; the record is not deleted under it.
    fn remove(&self) -> Verdict {
        Ruling::No(forbids())
    }

    /// More tiles and more bytes (never fewer than before; the region has already refused a count above its plan), done (`Ready`, with the kept file) or broken (`Failed`, with the code as told).
    fn told(&self, progress: &Progress) -> Next {
        match progress {
            Progress::Advanced { tiles, bytes } if *tiles >= self.tiles && *bytes >= self.bytes => {
                becomes(Downloading::new(*tiles, *bytes))
            }
            Progress::Finished { file, bytes } => becomes(Ready::new(file.clone(), *bytes)),
            Progress::Failed { code } => becomes(Failed::new(*code)),
            _ => closed(progress),
        }
    }
}

impl RegionState for Ready {
    fn name(&self) -> StateName {
        READY
    }

    fn to_as2(&self) -> StateRecord {
        let mut record = StateRecord::new(READY);
        for (name, value) in file_fields(&self.file) {
            record = record.with(name, value);
        }
        let (name, value) = number_field("bytes", self.bytes.bytes());
        record.with(name, value)
    }

    fn cancel(&self) -> Next {
        Ruling::No(forbids())
    }

    fn start(&self) -> Next {
        Ruling::No(forbids())
    }

    fn retry(&self) -> Next {
        Ruling::No(forbids())
    }

    fn remove(&self) -> Verdict {
        Ruling::Yes(())
    }

    /// A repeated `finished` with the SAME file answers the same (yes, nothing changes); another file is refused
    /// (`file-differs`). Everything else does not fit: a ready region is final.
    fn told(&self, progress: &Progress) -> Next {
        match progress {
            Progress::Finished { file, .. } if *file == self.file => becomes(self.clone()),
            Progress::Finished { .. } => Ruling::No(Refusal::new(MapCode::FileDiffers)),
            _ => closed(progress),
        }
    }
}
