//! The no of this crate, in the decision standard.
//!
//! Pattern: Result Object - a verdict is a `Ruling` of `fs-kernel-decision`; the reason answers for itself (`Why`).

use fs_kernel_decision::{ProblemKind, ReasonCode, Ruling, Status, Why};
use fs_kernel_registry::Keyed;
use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::contract_name::CheckedName;

/// What is wrong, as codes (ADR 0057); the program words them from its text objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MapCode {
    /// The map already has a layer of this kind with this content.
    DuplicateLayer,
    /// A stored query that cannot be asked (no kind, no group and no usable area).
    BadQuery,
    /// A layer kind that no reader is registered for.
    UnknownKind,
    /// A layer record that does not have the fields its kind needs.
    BadRecord,
    /// The map holds as many layers as its limit allows.
    TooManyLayers,
    /// The map has no such layer.
    NoSuchLayer,
    /// A position outside the list of layers.
    BadPosition,
    /// The state of the region does not allow this action (a ready region cannot be cancelled, a running one not removed).
    StateForbids,
    /// The region is bigger (in tiles) than a region may be.
    TooManyTiles,
    /// The person holds as many regions as may be held.
    TooManyRegions,
    /// A finished report names a file that is not there (or not the owner's): the same answer for both.
    NoSuchFile,
    /// A finished report names another file than the one the region is ready with.
    FileDiffers,
    /// A progress report that does not fit the state of the region.
    Unfit,
}

impl ErrorCode for MapCode {
    const PREFIX: &'static str = "map-error-";

    const ALL: &'static [Self] = &[
        Self::DuplicateLayer,
        Self::BadQuery,
        Self::UnknownKind,
        Self::BadRecord,
        Self::TooManyLayers,
        Self::NoSuchLayer,
        Self::BadPosition,
        Self::StateForbids,
        Self::TooManyTiles,
        Self::TooManyRegions,
        Self::NoSuchFile,
        Self::FileDiffers,
        Self::Unfit,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::DuplicateLayer => "duplicate-layer",
            Self::BadQuery => "bad-query",
            Self::UnknownKind => "unknown-kind",
            Self::BadRecord => "bad-record",
            Self::TooManyLayers => "too-many-layers",
            Self::NoSuchLayer => "no-such-layer",
            Self::BadPosition => "bad-position",
            Self::StateForbids => "state-forbids",
            Self::TooManyTiles => "too-many-tiles",
            Self::TooManyRegions => "too-many-regions",
            Self::NoSuchFile => "no-such-file",
            Self::FileDiffers => "file-differs",
            Self::Unfit => "unfit",
        }
    }
}

/// Pattern: Result Object - yes, or no with its [`Refusal`], or what is missing (`Ruling::NotYet`).
pub type Verdict = Ruling<(), Refusal>;

/// Pattern: Value Object - why something is not allowed: one code of this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(MapCode);

impl Refusal {
    /// The refusal with `code`.
    #[must_use]
    pub const fn new(code: MapCode) -> Self {
        Self(code)
    }

    /// The code of this crate, to fail with.
    #[must_use]
    pub const fn map_code(self) -> MapCode {
        self.0
    }
}

/// Pattern: Strategy - the kind of problem "the thing is there already, or not now".
struct Conflict;

impl Keyed for Conflict {
    fn key(&self) -> &'static str {
        "conflict"
    }
}

impl ProblemKind for Conflict {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(409);
        STATUS
    }
}

/// Pattern: Strategy - the kind of problem "what was handed in is not valid".
struct Invalid;

impl Keyed for Invalid {
    fn key(&self) -> &'static str {
        "invalid"
    }
}

impl ProblemKind for Invalid {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(422);
        STATUS
    }
}

/// Used only if a code name ever stopped being a dotted word; a test walks all codes.
const UNNAMED: ReasonCode = ReasonCode::fixed("map.refused");

impl Why for Refusal {
    fn kind(&self) -> &'static dyn ProblemKind {
        // A closed set of two kinds of problem, matched in this one place.
        match self.0 {
            MapCode::DuplicateLayer
            | MapCode::TooManyLayers
            | MapCode::StateForbids
            | MapCode::TooManyTiles
            | MapCode::TooManyRegions
            | MapCode::FileDiffers
            | MapCode::Unfit => &Conflict,
            MapCode::BadQuery
            | MapCode::UnknownKind
            | MapCode::BadRecord
            | MapCode::NoSuchLayer
            | MapCode::BadPosition
            | MapCode::NoSuchFile => &Invalid,
        }
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::parse(&format!("map.{}", self.0.as_str())).unwrap_or(UNNAMED)
    }
}
