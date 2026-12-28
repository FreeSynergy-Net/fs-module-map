//! The name of a region.
//!
//! Pattern: Value object – checked once; it can be shown and written into an archive, and is never a path.

use fs_core_code::Coded;

use crate::TileCode;

const LONGEST: usize = 64;

/// Pattern: Value object – 1 to 64 characters, no control character, no path separator.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RegionName(String);

impl RegionName {
    /// The name `text`.
    ///
    /// # Errors
    /// `policy`: empty, too long, or with a character a name must not have.
    pub fn new(text: &str) -> Result<Self, Coded<TileCode>> {
        let forbidden = |c: char| c.is_control() || c == '/' || c == '\\';
        let length = text.chars().count();
        if text.trim().is_empty() || length > LONGEST || text.chars().any(forbidden) {
            return Err(Coded::new(TileCode::Policy).with_text("limit", "region-name"));
        }
        Ok(Self(text.to_owned()))
    }

    /// The text, to show or to write.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    //! Pattern: Specification – each test is one promise of a name.

    use super::*;

    #[test]
    fn a_name_is_short_printable_and_no_path() {
        assert_eq!(RegionName::new("Köln 1").unwrap().as_str(), "Köln 1");
        assert!(RegionName::new(&"é".repeat(64)).is_ok());
        for bad in ["", "  ", "a/b", "a\\b", "a\nb", &"a".repeat(65)] {
            assert!(RegionName::new(bad).is_err(), "{bad:?}");
        }
    }
}
