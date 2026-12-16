//! The names of stored profiles and the refusals of the store.
//!
//! Pattern: Value Object check (the name of a stored profile is its key, the contract's [`ProfileRef`]: 1 to 64 of a-z, 0-9,
//! `-`, `_`, `.`, the first a letter or digit) and one maker per refusal.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::ProfileRef;

/// `text` as the key of a profile, exactly as given: nothing is trimmed or lowered into another name.
///
/// # Errors
/// `bad-arguments`: `text` is no profile key.
pub(super) fn checked(text: &str) -> Result<ProfileRef, Refusal> {
    ProfileRef::named(text)
}

/// Whether `a` and `b` are the same name, case ignored: so an older stored record cannot stand beside a key it differs
/// from only in case (shadowed by a shipped one, name taken).
pub(super) fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

pub(super) fn bad(detail: &str) -> Refusal {
    Refusal::from_wire("bad-arguments", 400, detail, None)
}

pub(super) fn forbidden(detail: &str) -> Refusal {
    Refusal::from_wire("forbidden", 403, detail, None)
}

pub(super) fn missing(detail: &str) -> Refusal {
    Refusal::from_wire("not-found", 404, detail, None)
}

pub(super) fn taken(detail: &str) -> Refusal {
    Refusal::from_wire("conflict", 409, detail, None)
}

pub(super) fn unavailable(detail: &str) -> Refusal {
    Refusal::from_wire("unavailable", 503, detail, None)
}
