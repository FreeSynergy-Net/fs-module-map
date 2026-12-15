//! The states the module can read back.
//!
//! Pattern: Registry - the reader of every state of a region, by the state name; filled by the composition root. A new state is
//! one reader plus one `register` call (and no change to the others).

use fs_kernel_registry::{Keyed, Refused, Registry};
use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{FileRef, MediaType, Reference};
use fs_tiles::{ByteSize, TileCode, TileCount};

use crate::{
    Cancelled, Downloading, Failed, FieldName, FieldValue, MapCode, Planned, Ready, Refusal,
    RegionState, StateRecord,
};

/// Pattern: Strategy in a Registry - rebuilds ONE state from its stored form. Its [`Keyed::key`] is the state name.
pub trait StateReader: Keyed + Send + Sync {
    /// The state the `record` of this name describes.
    ///
    /// # Errors
    /// `bad-record`: a field is missing or has the wrong shape.
    fn read(&self, record: &StateRecord) -> Result<Box<dyn RegionState>, Refusal>;
}

/// Pattern: Registry - the readers of the states by name; `from_as2` is the only way back from a record to a state.
pub struct StateKinds {
    readers: Registry<dyn StateReader>,
}

fn bad() -> Refusal {
    Refusal::new(MapCode::BadRecord)
}

fn text<'a>(record: &'a StateRecord, name: &str) -> Result<&'a str, Refusal> {
    match record.get(&FieldName::parse(name).map_err(|_| bad())?) {
        Some(FieldValue::Text(t)) => Ok(t),
        _ => Err(bad()),
    }
}

fn count(record: &StateRecord, name: &str) -> Result<u64, Refusal> {
    text(record, name)?.parse().map_err(|_| bad())
}

/// The fields of a number the record keeps as exact decimal text (a number of bytes can be larger than a float holds).
pub(crate) fn number_field(name: &'static str, value: u64) -> (FieldName, FieldValue) {
    (FieldName::fixed(name), FieldValue::Text(value.to_string()))
}

fn hex(bytes: &[u8; 32]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::with_capacity(64), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

fn unhex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.is_ascii() {
        return None;
    }
    let mut out = [0_u8; 32];
    for (at, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// The three fields a kept file is written into.
pub(crate) fn file_fields(file: &FileRef) -> [(FieldName, FieldValue); 3] {
    use fs_kernel_types::BasicValue as _;
    [
        (
            FieldName::fixed("file.iri"),
            FieldValue::Text(file.iri.canonical()),
        ),
        (
            FieldName::fixed("file.sha256"),
            FieldValue::Text(hex(&file.sha256)),
        ),
        (
            FieldName::fixed("file.media-type"),
            FieldValue::Text(file.media_type.0.clone()),
        ),
    ]
}

/// The kept file the three texts name: where it is (a reference), its SHA-256 as 64 hexadecimal digits, and its media type.
///
/// # Errors
/// `bad-record`: the reference or the checksum is no good.
pub fn file_ref_of(iri: &str, sha256_hex: &str, media_type: &str) -> Result<FileRef, Refusal> {
    use fs_kernel_types::BasicValue as _;
    Ok(FileRef {
        iri: Reference::parse(iri).map_err(|_| bad())?,
        sha256: unhex(sha256_hex).ok_or_else(bad)?,
        media_type: MediaType(media_type.to_owned()),
    })
}

fn file_of(record: &StateRecord) -> Result<FileRef, Refusal> {
    file_ref_of(
        text(record, "file.iri")?,
        text(record, "file.sha256")?,
        text(record, "file.media-type")?,
    )
}

/// The code a text names (`ErrorCode::as_str` of `TileCode`), if it names one.
#[must_use]
pub fn tile_code_named(text: &str) -> Option<TileCode> {
    TileCode::ALL.iter().copied().find(|c| c.as_str() == text)
}

macro_rules! reader {
    ($(#[$doc:meta])* $reader:ident, $key:literal, |$record:ident| $build:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug)]
        struct $reader;

        impl Keyed for $reader {
            fn key(&self) -> &'static str {
                $key
            }
        }

        impl StateReader for $reader {
            fn read(&self, $record: &StateRecord) -> Result<Box<dyn RegionState>, Refusal> {
                let state: Box<dyn RegionState> = Box::new($build);
                Ok(state)
            }
        }
    };
}

reader!(
    /// Pattern: Strategy in a Registry - reads `region.planned`.
    PlannedReader,
    "region.planned",
    |_record| Planned
);
reader!(
    /// Pattern: Strategy in a Registry - reads `region.downloading` with the last progress.
    DownloadingReader,
    "region.downloading",
    |record| Downloading::new(
        TileCount::new(count(record, "tiles")?),
        ByteSize::new(count(record, "bytes")?)
    )
);
reader!(
    /// Pattern: Strategy in a Registry - reads `region.ready` with its kept file.
    ReadyReader,
    "region.ready",
    |record| Ready::new(file_of(record)?, ByteSize::new(count(record, "bytes")?))
);
reader!(
    /// Pattern: Strategy in a Registry - reads `region.failed` with its code.
    FailedReader,
    "region.failed",
    |record| Failed::new(tile_code_named(text(record, "code")?).ok_or_else(bad)?)
);
reader!(
    /// Pattern: Strategy in a Registry - reads `region.cancelled`.
    CancelledReader,
    "region.cancelled",
    |_record| Cancelled
);

impl StateKinds {
    /// No state at all; the composition root adds the readers it wants.
    #[must_use]
    pub fn new() -> Self {
        Self {
            readers: Registry::new(),
        }
    }

    /// The five states of this crate.
    ///
    /// # Panics
    /// Never: the five state names differ (a test builds it).
    #[must_use]
    pub fn standard() -> Self {
        let mut kinds = Self::new();
        for reader in [
            Box::new(PlannedReader) as Box<dyn StateReader>,
            Box::new(DownloadingReader),
            Box::new(ReadyReader),
            Box::new(FailedReader),
            Box::new(CancelledReader),
        ] {
            kinds
                .register(reader)
                .expect("the standard states have different names");
        }
        kinds
    }

    /// Adds the reader of one more state.
    ///
    /// # Errors
    /// [`Refused`]: the state name is in use; nothing changed.
    pub fn register(&mut self, reader: Box<dyn StateReader>) -> Result<&mut Self, Refused> {
        self.readers.register(reader)?;
        Ok(self)
    }

    /// The state a stored `record` describes, found by its name.
    ///
    /// # Errors
    /// `unknown-kind`: no reader for the name; `bad-record`: the reader refuses the fields.
    pub fn from_as2(&self, record: &StateRecord) -> Result<Box<dyn RegionState>, Refusal> {
        self.readers
            .get(record.name().as_str())
            .ok_or_else(|| Refusal::new(MapCode::UnknownKind))?
            .read(record)
    }
}

impl Default for StateKinds {
    /// No state at all, like [`StateKinds::new`].
    fn default() -> Self {
        Self::new()
    }
}
