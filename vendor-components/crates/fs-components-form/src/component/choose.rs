//! The port that answers which component draws a value.
//!
//! Pattern: Registry with Null Object – value kind × role gives the one component; the family is the type parameter.

use std::sync::Arc;

use fs_types::value_kind::ValueKindName;

use super::ComponentRole;
use crate::state::Reason;

/// Pattern: Value Object – the answer of the registry. A closed set.
#[derive(Debug)]
pub enum ComponentChoice<C: ?Sized> {
    /// The component made for this kind.
    Own(Arc<C>),
    /// The generic one of a whole kind (the Null Object), marked and listed.
    Stopgap(Arc<C>),
    /// A leaf kind nothing renders (code `renders-none`): no silent fall back.
    Unrendered(Reason),
    /// A kind this reader does not know: the fallback is drawn with input locked (the host tells `Write` = `No(why)`).
    Unknown {
        /// What is drawn instead.
        fallback: Arc<C>,
        /// Why it is locked.
        why: Reason,
    },
}

/// Pattern: Registry – implemented over the catalog; `C` is the trait object of what draws one value in a family
/// (`dyn ValueOnFlat`, `dyn Thing`).
pub trait ChooseComponent<C: ?Sized>: Send + Sync {
    /// The component for `kind` in `role`.
    fn choose(&self, kind: &ValueKindName, role: &ComponentRole) -> ComponentChoice<C>;
}
