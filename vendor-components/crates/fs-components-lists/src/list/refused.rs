//! Why a form `rows` is not bound to the list.
//!
//! Pattern: Value Object (a `Why` of the decision standard) – a closed set of the faults of a source; turned into the words of a
//! `Reason` only at the edge (`BindRefused`).

use fs_components_commands::TextKey;
use fs_components_core::flat::BindRefused;
use fs_components_form::state::Reason;
use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};
use fs_kernel_registry::Keyed;

/// Pattern: Value Object – the problem kind of a source that does not fit: 422.
struct Unfit;

impl Keyed for Unfit {
    fn key(&self) -> &'static str {
        "invalid"
    }
}

impl ProblemKind for Unfit {
    fn status(&self) -> Status {
        Status::fixed(422)
    }
}

static UNFIT: Unfit = Unfit;

/// Pattern: Value Object – what is wrong with the form offered to the list. A closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowsRefused {
    /// A row has a key that is neither an IRI nor a word: it names no item.
    KeyNotAnItem,
    /// A cell holds text its value kind refuses.
    CellNotText,
    /// Two rows carry one key.
    KeyTwice,
}

impl RowsRefused {
    const fn word(self) -> &'static str {
        match self {
            Self::KeyNotAnItem => "list.key-not-an-item",
            Self::CellNotText => "list.cell-not-text",
            Self::KeyTwice => "list.key-twice",
        }
    }
}

impl Why for RowsRefused {
    fn kind(&self) -> &'static dyn ProblemKind {
        &UNFIT
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed(self.word())
    }
}

impl From<RowsRefused> for BindRefused {
    fn from(why: RowsRefused) -> Self {
        Self(Reason::new(
            &why,
            TextKey::new(format!("state.refused.{}", why.word())),
        ))
    }
}
