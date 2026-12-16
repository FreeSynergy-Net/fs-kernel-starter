//! The key `has` of a block: the capabilities its component declares (`shows-many`, `pages` ...), in the words of the fields of
//! `Capabilities`. A kit row compares them with what the mounted handle reports ([`super::BlockSpec::has`]).
//!
//! Pattern: Value Object (words of the one word rule), read by a small parser as `reports` is.

use toml::{Table, Value};

use super::codes::{AcceptsCode, keys};
use fs_types::coded::Coded;
use fs_types::{CheckedName, KindKey};

/// `has`: absent = the block declares no capability; else a list of words, each once. A wrong key is `layout-invalid` with field `has`.
pub(super) fn read_has(
    block: &str,
    body: &Table,
    problems: &mut Vec<Coded<AcceptsCode>>,
) -> Vec<KindKey> {
    let Some(value) = body.get("has") else {
        return Vec::new();
    };
    let mut out: Vec<KindKey> = Vec::new();
    let known = value.as_array().is_some_and(|list| {
        list.iter().all(
            |entry| match Value::as_str(entry).and_then(|w| KindKey::parse(w).ok()) {
                Some(view) if !out.contains(&view) => {
                    out.push(view);
                    true
                }
                _ => false,
            },
        )
    });
    if !known {
        problems.push(
            Coded::new(AcceptsCode::LayoutInvalid)
                .with_text(keys::BLOCK, block)
                .with_text(keys::FIELD, "has"),
        );
    }
    out
}
