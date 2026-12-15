//! The states of an offline region.
//!
//! Pattern: State - five objects behind `RegionState`; each one says what it allows. The set can grow (a paused state) without
//! touching the others.

use fs_tiles::{ByteSize, TileCode, TileCount};

use crate::{PackageName, Progress, RegionState, StateName, Verdict, region_state::Next};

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

/// Pattern: State - the order is written down; nothing has run.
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

/// Pattern: State - the package is complete; it holds the name the host keeps it under (the file is the host's).
#[derive(Clone, Debug)]
pub struct Ready {
    package: PackageName,
    bytes: ByteSize,
}

impl Ready {
    /// Ready, with the package `package` of `bytes`.
    #[must_use]
    pub const fn new(package: PackageName, bytes: ByteSize) -> Self {
        Self { package, bytes }
    }

    /// The name the host keeps the package under.
    #[must_use]
    pub const fn package(&self) -> &PackageName {
        &self.package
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
#[derive(Clone, Copy, Debug)]
pub struct Cancelled;

/// One impl per state keeps the bodies of the trait in the file of the rules: the bodies follow in MP-3.
macro_rules! todo_state {
    ($state:ty, $name:ident) => {
        impl RegionState for $state {
            fn name(&self) -> StateName {
                $name
            }

            fn cancel(&self) -> Next {
                todo!("MP-3")
            }

            fn retry(&self) -> Next {
                todo!("MP-3")
            }

            fn remove(&self) -> Verdict {
                todo!("MP-3")
            }

            fn told(&self, _progress: &Progress) -> Next {
                todo!("MP-3")
            }
        }
    };
}

todo_state!(Planned, PLANNED);
todo_state!(Downloading, DOWNLOADING);
todo_state!(Ready, READY);
todo_state!(Failed, FAILED);
todo_state!(Cancelled, CANCELLED);
