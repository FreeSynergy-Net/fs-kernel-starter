//! TEMPORARY, remove in the pin-wave bundle in which the ten old-shape modules (person, settings, catalog, capture, event, files, group, packages, planning, recipe) regenerate commands.json with blueprint f99a18f2.
//!
//! The OLD shape of the help text of a command: an inline map `"text": {"en": "...", "de": "..."}`. The new shape (the NAME of a text
//! object, resolved from the module's packed texts) is read by `read_texts`; nothing of that is mixed in here and nothing of this is
//! mixed into the parser (`read::parse_in` only chooses the branch by the JSON type of `text`).
//!
//! Deleting it: remove this file, its `mod` line in `registry.rs`, the `Value::Object` arm in `read::parse_in`, the fixtures under
//! `tests/data/old-shape/`, `tests/old_shape_modules.rs` and the card in CHECKLIST.md. `tests/old_shape_modules.rs` fails while the list
//! `OLD_SHAPE_MODULES` is not empty and this file is gone, and while the list is empty and this file is still here.
//!
//! Pattern: Reader of one legacy shape (a map without both languages is refused, never guessed).

use serde_json::Value;

use super::model::{Cause, Refusal};

/// The English and the German text of the inline map `map`.
pub(super) fn read(map: &Value) -> Result<(String, String), Refusal> {
    let one = |key: &str| {
        map.get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(Refusal::Unreadable(Cause::CommandHelp))
    };
    Ok((one("en")?, one("de")?))
}
