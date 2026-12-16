//! The typed value of a cell.
//!
//! Pattern: Value Object (sum of the kinds a cell holds) — built once at the edge of the input from what was typed and checked there
//! (parse, don't validate); the host maps it to its own record value.

use fs_types::Measure;

use crate::Kind;

/// A value of one field kind in its canonical text (checked by the kind's own rule before it is built).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindValue {
    kind: Kind,
    canonical: String,
}

impl KindValue {
    /// The value `canonical` of `kind`; the caller has checked it with the kind's rule (`TextCell` does).
    pub(super) fn new(kind: Kind, canonical: String) -> Self {
        Self { kind, canonical }
    }

    /// Which kind.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The canonical text.
    pub fn canonical(&self) -> &str {
        &self.canonical
    }
}

/// What a cell holds, typed by its column's kind.
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    /// A value of a field kind (text, date, link ...).
    Kind(KindValue),
    /// An amount with its unit (money is a currency unit).
    Measure(Measure),
}
