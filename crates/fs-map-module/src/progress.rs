//! What the host tells the module about a download.
//!
//! Pattern: Observer (the event side) - the host runs the download and tells the state; the module only records it. It
//! reaches the module as its own commands (`region.progress`, `region.finished`); this is the in-process form.

use fs_tiles::{ByteSize, TileCode, TileCount};

use fs_kernel_types::FileRef;

/// Pattern: Value Object - one report of the host about a region order. A closed set of three reports; each state decides
/// itself what a report means to it ([`RegionState::told`](crate::RegionState::told)), so no `match` over it leaves this crate.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Progress {
    /// So many tiles are written, so many bytes so far.
    Advanced {
        /// Tiles written so far.
        tiles: TileCount,
        /// Bytes written so far.
        bytes: ByteSize,
    },
    /// The package is complete: the host kept it as a file on the person's own seat.
    Finished {
        /// The kept `PMTiles` file (a file of the files store, with its checksum).
        file: FileRef,
        /// The size of the package.
        bytes: ByteSize,
    },
    /// The host's `RegionDownload` said no or broke (terms, too many tiles, source unavailable ...); the code is kept as told.
    Failed {
        /// What went wrong.
        code: TileCode,
    },
}
