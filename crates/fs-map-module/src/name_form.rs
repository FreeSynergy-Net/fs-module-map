//! The one form of every dotted name of this crate.
//!
//! Pattern: Value Object helper - the form is checked in ONE place, at run time (`parse`) and at compile time (`fixed`).

use fs_kernel_types::TypeProblem;

/// The longest dotted name, in bytes.
pub const DOTTED_MAX: usize = 64;

/// `[a-z][a-z0-9._-]*`, at most [`DOTTED_MAX`] bytes; the same word the decision standard and the registry use.
pub(crate) const fn dotted(text: &str) -> Result<(), TypeProblem> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Err(TypeProblem::Empty);
    }
    if bytes.len() > DOTTED_MAX {
        return Err(TypeProblem::TooLong);
    }
    if !bytes[0].is_ascii_lowercase() {
        return Err(TypeProblem::Character);
    }
    let mut at = 1;
    while at < bytes.len() {
        let b = bytes[at];
        if !(b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-' || b == b'_') {
            return Err(TypeProblem::Character);
        }
        at += 1;
    }
    Ok(())
}
