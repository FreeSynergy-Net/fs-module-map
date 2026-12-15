//! The look at the raw bytes before any parser sees them.
//!
//! Pattern: Guard (Chain of Responsibility, three checks in order) - size, text, depth; only then the JSON is parsed.
use crate::{OwsCode, OwsLimits, OwsRefusal};

/// The text of `bytes`, when it is small enough, UTF-8 and not nested deeper than the limit.
pub(crate) fn guarded<'a>(bytes: &'a [u8], limits: &OwsLimits) -> Result<&'a str, OwsRefusal> {
    if bytes.len() > limits.bytes() {
        return Err(OwsRefusal::new(OwsCode::Oversize));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| OwsRefusal::new(OwsCode::NotUtf8))?;
    if depth_of(bytes) > limits.depth() {
        return Err(OwsRefusal::new(OwsCode::TooDeep));
    }
    Ok(text)
}

/// The deepest nesting of `[` and `{` outside strings (a byte scan: it cannot overflow a stack).
fn depth_of(bytes: &[u8]) -> usize {
    let (mut depth, mut deepest) = (0_usize, 0_usize);
    let (mut in_string, mut escaped) = (false, false);
    for &b in bytes {
        if in_string {
            match (escaped, b) {
                (true, _) => escaped = false,
                (false, b'\\') => escaped = true,
                (false, b'"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'[' | b'{' => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    deepest
}
