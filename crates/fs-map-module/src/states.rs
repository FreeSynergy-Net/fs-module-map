//! The states of an offline region.
//!
//! Pattern: State - five objects behind `RegionState`; each one says what it allows. The set can grow (a paused state) without
//! touching the others.

use fs_tiles::{ByteSize, TileCode, TileCount};

use fs_kernel_types::FileRef;

use fs_kernel_decision::Ruling;
use fs_kernel_types::coded::ErrorCode as _;

use crate::state_kinds::{file_fields, number_field};
use crate::{
    FieldName, FieldValue, MapCode, Progress, Refusal, RegionState, StateName, StateRecord,
    Verdict, region_state::Next,
};

macro_rules! state_name {
    ($const:ident, $word:literal) => {
        const $const: StateName = StateName::fixed($word);
    };
}

state_name!(PLANNED, "region.planned");
state_name!(DOWNLOADING, "region.downloading");
state_name!(READY, "region.ready");
state_name!(FAILED, "region.failed");
state_name!(CANCELLED, "region.cancelled");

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

/// The refusal "this state does not allow that".
fn forbids() -> Refusal {
    Refusal::new(MapCode::StateForbids)
}

/// The refusal "this report does not fit this state".
fn unfit() -> Refusal {
    Refusal::new(MapCode::Unfit)
}

/// The next state, as the yes of a ruling.
fn becomes(state: impl RegionState + 'static) -> Next {
    Ruling::Yes(Box::new(state))
}

/// What a state that no host report can move says to the report: it does not fit.
fn closed(progress: &Progress) -> Next {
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
