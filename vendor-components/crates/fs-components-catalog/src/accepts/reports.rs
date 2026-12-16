//! The key `reports` of a block (contract 0.17): what its component tells the page on its own. A host asks the block
//! ([`super::BlockSpec::reports_choice`]) and keeps no list of block names.
//!
//! Pattern: Value Object (closed words of the contract), read by a small parser as `forms` and `renders` are.

use toml::{Table, Value};

use super::codes::{AcceptsCode, keys};
use fs_types::coded::Coded;

/// One thing a component reports to the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Report {
    /// The record the reader chose, to the page scope under the name of the place.
    Choice,
}

impl Report {
    fn from_key(word: &str) -> Option<Self> {
        (word == "choice").then_some(Self::Choice)
    }
}

/// `reports`: absent = nothing; else a list of known words, each once. A wrong key is `layout-invalid` with field `reports`.
pub(super) fn read_reports(
    block: &str,
    body: &Table,
    problems: &mut Vec<Coded<AcceptsCode>>,
) -> Vec<Report> {
    let Some(value) = body.get("reports") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let known = value.as_array().is_some_and(|list| {
        list.iter().all(
            |entry| match Value::as_str(entry).and_then(Report::from_key) {
                Some(report) if !out.contains(&report) => {
                    out.push(report);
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
                .with_text(keys::FIELD, "reports"),
        );
    }
    out
}
