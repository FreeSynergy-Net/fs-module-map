//! Why tile work is not done, as codes (ADR 0057).
//!
//! Pattern: Value object – the catalog of this crate family behind the shared `ErrorCode` of `fs-core-code`.

use fs_core_code::ErrorCode;

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TileCode {
    /// A tile coordinate outside the pyramid.
    InvalidTile,
    /// A zoom above the limit, or a range upside down.
    InvalidZoom,
    /// More bytes than the limits allow.
    TooLarge,
    /// An archive that does not hold vector tiles.
    ArchiveKind,
    /// An archive in a compression we do not read.
    ArchiveCompression,
    /// The data behind a source changed while it was read.
    SourceModified,
    /// A source that cannot answer now, or none at all.
    SourceUnavailable,
    /// A rule forbids it, among them a limit past its ceiling.
    Policy,
    /// The file system failed.
    Io,
    /// Stopped on request.
    Cancelled,
    /// A region of more tiles than the limit.
    TooManyTiles,
    /// The terms of the source forbid this use.
    TermsForbid,
    /// A cache folder that is relative, a link, someone else's or open to others.
    CachePlace,
    /// A tile written out of the order of the tile ids.
    OutOfOrder,
    /// A tile that is not of the area being written.
    OutsideCoverage,
    /// An archive without a single tile.
    Empty,
}

impl ErrorCode for TileCode {
    const PREFIX: &'static str = "tiles-error-";

    const ALL: &'static [Self] = &[
        Self::InvalidTile,
        Self::InvalidZoom,
        Self::TooLarge,
        Self::ArchiveKind,
        Self::ArchiveCompression,
        Self::SourceModified,
        Self::SourceUnavailable,
        Self::Policy,
        Self::Io,
        Self::Cancelled,
        Self::TooManyTiles,
        Self::TermsForbid,
        Self::CachePlace,
        Self::OutOfOrder,
        Self::OutsideCoverage,
        Self::Empty,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::InvalidTile => "invalid-tile",
            Self::InvalidZoom => "invalid-zoom",
            Self::TooLarge => "too-large",
            Self::ArchiveKind => "archive-kind",
            Self::ArchiveCompression => "archive-compression",
            Self::SourceModified => "source-modified",
            Self::SourceUnavailable => "source-unavailable",
            Self::Policy => "policy",
            Self::Io => "io",
            Self::Cancelled => "cancelled",
            Self::TooManyTiles => "too-many-tiles",
            Self::TermsForbid => "terms-forbid",
            Self::CachePlace => "cache-place",
            Self::OutOfOrder => "out-of-order",
            Self::OutsideCoverage => "outside-coverage",
            Self::Empty => "empty",
        }
    }
}
