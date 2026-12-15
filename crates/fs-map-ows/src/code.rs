//! The no of the import, as codes.
//!
//! Pattern: Result Object - a code and nothing else; foreign text is never echoed (the program words the code from its texts).

/// Why a whole file is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OwsCode {
    /// More bytes than the limit.
    Oversize,
    /// Not valid UTF-8.
    NotUtf8,
    /// Nested deeper than the limit.
    TooDeep,
    /// Not JSON (also truncated JSON, a number out of range, `NaN`).
    BadJson,
    /// More layers than the limit.
    TooManyLayers,
    /// A field this reader does not know.
    UnknownField,
    /// Valid JSON of the wrong shape (a missing member, the wrong kind of value).
    BadShape,
    /// A name (map title, style, layer id) that is not acceptable.
    BadName,
    /// A coordinate that is not a WGS-84 position.
    BadCoordinate,
    /// Two layers with the same name.
    DuplicateLayerName,
    /// Two layers of the same source.
    DuplicateSource,
}

impl OwsCode {
    /// The code word, for the program's texts.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Oversize => "ows-oversize",
            Self::NotUtf8 => "ows-not-utf8",
            Self::TooDeep => "ows-too-deep",
            Self::BadJson => "ows-bad-json",
            Self::TooManyLayers => "ows-too-many-layers",
            Self::UnknownField => "ows-unknown-field",
            Self::BadShape => "ows-bad-shape",
            Self::BadName => "ows-bad-name",
            Self::BadCoordinate => "ows-bad-coordinate",
            Self::DuplicateLayerName => "ows-duplicate-layer-name",
            Self::DuplicateSource => "ows-duplicate-source",
        }
    }
}

/// Pattern: Value Object - the refusal of a whole file: one code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwsRefusal(OwsCode);

impl OwsRefusal {
    /// The refusal with `code`.
    #[must_use]
    pub const fn new(code: OwsCode) -> Self {
        Self(code)
    }

    /// The code.
    #[must_use]
    pub const fn code(self) -> OwsCode {
        self.0
    }
}

/// Why one layer of an accepted file was left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SkipCode {
    /// The layer names no source of ours (a URL, a service of the file): never followed.
    NoSourceName,
    /// The source name is not enabled by the person: enable it, then import again.
    SourceNotEnabled,
}

impl SkipCode {
    /// The code word, for the program's texts.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoSourceName => "ows-no-source-name",
            Self::SourceNotEnabled => "ows-source-not-enabled",
        }
    }
}

/// Pattern: Value Object - a layer left out: its place in the file and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skipped {
    /// The position of the layer in the file (0 = first).
    pub position: usize,
    /// Why it was left out.
    pub code: SkipCode,
}
