//! How a source is named in the file.
//!
//! Pattern: Value Object helper - the one form of a source reference; the same word is written and read.
use fs_kernel_types::contract_name::CheckedName;
use fs_map_module::SourceName;

/// The scheme that marks a NAME of the host's source list. Anything else (`https:` ...) is a URL and is never followed.
pub(crate) const SCHEME: &str = "fs-source:";

/// The source name a reference holds, or none (a URL, an empty or ill-formed name).
pub(crate) fn named(href: &str) -> Option<SourceName> {
    href.strip_prefix(SCHEME)
        .and_then(|n| SourceName::parse(n).ok())
}
