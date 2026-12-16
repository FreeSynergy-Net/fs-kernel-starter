//! The key `mark` of a block (contract 0.18): what its component does with the actor mark of a record (the channel `mark`). An AI is
//! always marked, so a block that says nothing must not get a source that fills the channel: the host asks
//! [`super::BlockSpec::check_mark`] before it binds and keeps no list of block names.
//!
//! Pattern: Specification (a closed word of the contract, one rule that refuses), read by a small parser as `reports` is.

use toml::{Table, Value};

use super::catalog::BlockSpec;
use super::codes::{AcceptsCode, keys};
use fs_types::coded::Coded;

/// The channel of a form that carries the kind of actor.
pub const MARK_CHANNEL: &str = "mark";

/// What a block does with the channel `mark`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MarkRule {
    /// Not said: it may show a record and would drop the mark, so such a source is refused.
    #[default]
    Refused,
    /// `drawn`: it draws the mark beside every name of a record.
    Drawn,
    /// `no-name`: it shows no record, so there is nothing to mark.
    NoName,
}

impl BlockSpec {
    /// Whether a source that fills the channels `filled` may be bound to this block.
    ///
    /// # Errors
    /// `mark-not-drawn` (parameter `block`) when the source fills `mark` and the block neither draws it nor shows no record.
    pub fn check_mark(&self, filled: &[&str]) -> Result<(), Coded<AcceptsCode>> {
        if !matches!(self.mark, MarkRule::Drawn | MarkRule::NoName)
            && filled.contains(&MARK_CHANNEL)
        {
            return Err(
                Coded::new(AcceptsCode::MarkNotDrawn).with_text(keys::BLOCK, self.name.as_str())
            );
        }
        Ok(())
    }
}

/// `mark`: absent = refused; else `drawn` or `no-name`. Anything else is `layout-invalid` with field `mark`.
pub(super) fn read_mark(
    block: &str,
    body: &Table,
    problems: &mut Vec<Coded<AcceptsCode>>,
) -> MarkRule {
    match body.get("mark").map(Value::as_str) {
        None => MarkRule::Refused,
        Some(Some("drawn")) => MarkRule::Drawn,
        Some(Some("no-name")) => MarkRule::NoName,
        Some(_) => {
            problems.push(
                Coded::new(AcceptsCode::LayoutInvalid)
                    .with_text(keys::BLOCK, block)
                    .with_text(keys::FIELD, "mark"),
            );
            MarkRule::Refused
        }
    }
}
