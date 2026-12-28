//! The name of a tile source in the host's source list.
//!
//! Pattern: Value object – checked once; lower kebab case, so it is a safe settings key and never a path.
//!
//! It is NOT `fs_delivery::SourceId` (the identity of a source in the delivery base); this is only the name the
//! host's source list gives a source, the key under which its setting stands.

use fs_core_code::Coded;

use crate::TileCode;

const LONGEST: usize = 48;

/// Pattern: Value object – 1 to 48 characters of `a-z`, `0-9` and single `-`, not starting or ending with `-`.
/// Not `fs_delivery::SourceId`: that one identifies a source in the delivery base, this one names it in a list.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceName(String);

impl SourceName {
    /// The name `text`.
    ///
    /// # Errors
    /// `policy`: empty, too long, upper case, or with a character a name must not have.
    pub fn new(text: &str) -> Result<Self, Coded<TileCode>> {
        let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        let bad_edge = text.starts_with('-') || text.ends_with('-') || text.contains("--");
        if text.is_empty() || text.len() > LONGEST || bad_edge || !text.chars().all(allowed) {
            return Err(Coded::new(TileCode::Policy).with_text("limit", "source-name"));
        }
        Ok(Self(text.to_owned()))
    }

    /// The text, to show or to use as a key.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SourceName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    //! Pattern: Specification – each test is one promise of a name.

    use super::*;

    #[test]
    fn a_name_is_lower_kebab_and_short() {
        assert_eq!(SourceName::new("osm-de-2").unwrap().as_str(), "osm-de-2");
        assert_eq!(SourceName::new("osm-de").unwrap().to_string(), "osm-de");
        assert!(SourceName::new(&"a".repeat(48)).is_ok());
        for bad in [
            "",
            "Osm",
            "a b",
            "a/b",
            "a_b",
            "-a",
            "a-",
            "a--b",
            "é",
            "a\n",
            &"a".repeat(49),
        ] {
            assert!(SourceName::new(bad).is_err(), "{bad:?}");
        }
    }
}
