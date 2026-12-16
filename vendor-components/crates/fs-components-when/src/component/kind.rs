//! The value kinds the draft of a time input holds.
//!
//! Pattern: Adapter – a leaf kind of fs-types behind the shared trait, with a Null Object for any other kind.

use std::sync::OnceLock;

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{
    BasicKind, Canonical, Part, StandardName, ValueKind, ValueKindName, Written,
};

/// Pattern: Adapter – a leaf value kind of fs-types (`BasicKind::of` lends it for the whole run) as the shared
/// `Arc<dyn ValueKind>` the [`Draft`](fs_components_form::capability::Draft) holds.
#[derive(Debug)]
pub(super) struct LeafKind(pub(super) &'static BasicKind);

impl ValueKind for LeafKind {
    fn name(&self) -> &ValueKindName {
        self.0.name()
    }

    fn standard(&self) -> &StandardName {
        self.0.standard()
    }

    fn parts(&self) -> &[Part] {
        self.0.parts()
    }

    fn check(&self, written: &Written) -> Result<Canonical, TypeProblem> {
        self.0.check(written)
    }
}

/// Pattern: Null Object – a kind this input does not serve: no text is a value of it.
#[derive(Debug)]
pub(super) struct NotOfTime(pub(super) ValueKindName);

impl ValueKind for NotOfTime {
    fn name(&self) -> &ValueKindName {
        &self.0
    }

    fn standard(&self) -> &StandardName {
        static NONE: OnceLock<StandardName> = OnceLock::new();
        NONE.get_or_init(|| StandardName::parse("none").expect("a constant name"))
    }

    fn parts(&self) -> &[Part] {
        &[]
    }

    fn check(&self, _written: &Written) -> Result<Canonical, TypeProblem> {
        Err(TypeProblem::NotALeaf)
    }
}
