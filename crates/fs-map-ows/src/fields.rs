//! Strict reading of JSON objects.
//!
//! Pattern: Parse, don't validate (helper) - each member is turned into what it must be, or refused by code.
use serde_json::{Map, Value};

use crate::{OwsCode, OwsRefusal};

/// A JSON object.
pub(crate) type Obj = Map<String, Value>;

fn refuse(code: OwsCode) -> OwsRefusal {
    OwsRefusal::new(code)
}

/// `value` as an object.
pub(crate) fn object(value: &Value) -> Result<&Obj, OwsRefusal> {
    value.as_object().ok_or_else(|| refuse(OwsCode::BadShape))
}

/// Refuses an object that has a member outside `allowed`.
pub(crate) fn only(obj: &Obj, allowed: &[&str]) -> Result<(), OwsRefusal> {
    if obj.keys().all(|k| allowed.contains(&k.as_str())) {
        Ok(())
    } else {
        Err(refuse(OwsCode::UnknownField))
    }
}

/// The text member `key`, if there is one (a member of another kind is refused).
pub(crate) fn text<'a>(obj: &'a Obj, key: &str) -> Result<Option<&'a str>, OwsRefusal> {
    obj.get(key)
        .map(|v| v.as_str().ok_or_else(|| refuse(OwsCode::BadShape)))
        .transpose()
}

/// The array member `key`, if there is one.
pub(crate) fn array<'a>(obj: &'a Obj, key: &str) -> Result<Option<&'a [Value]>, OwsRefusal> {
    obj.get(key)
        .map(|v| {
            v.as_array()
                .map(Vec::as_slice)
                .ok_or_else(|| refuse(OwsCode::BadShape))
        })
        .transpose()
}

/// The finite number `v`; anything else is no coordinate.
pub(crate) fn number(v: &Value) -> Result<f64, OwsRefusal> {
    match v.as_f64() {
        Some(n) if n.is_finite() => Ok(n),
        Some(_) => Err(refuse(OwsCode::BadCoordinate)),
        None => Err(refuse(OwsCode::BadShape)),
    }
}
