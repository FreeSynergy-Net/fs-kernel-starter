//! The key `views` of a block: the views its component can draw. A host enables the menu line of a view from here
//! ([`super::BlockSpec::views`]), without mounting anything.
//!
//! Pattern: Value Object (words of the one word rule), read by a small parser as `reports` is.

use toml::{Table, Value};

use super::codes::{AcceptsCode, keys};
use fs_types::coded::Coded;
use fs_types::{CheckedName, KindKey};

/// `views`: absent = the block has no views; else a list of words, each once. A wrong key is `layout-invalid` with field `views`.
pub(super) fn read_views(
    block: &str,
    body: &Table,
    problems: &mut Vec<Coded<AcceptsCode>>,
) -> Vec<KindKey> {
    let Some(value) = body.get("views") else {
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
                .with_text(keys::FIELD, "views"),
        );
    }
    out
}
