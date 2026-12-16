//! A model that is, or holds, a list.
//!
//! Pattern: Interface – the edge from a kind's own model to the list it extends.

use fs_components_form::capability::Listed;

use super::ListModel;

/// Pattern: Interface – a model that is (or holds) a list. A kind with more facts (a tree with its edges) extends by HOLDING a
/// [`ListModel`] and delegating `listing()` to it, never by copying it.
pub trait ListShaped: Listed {
    /// The list inside.
    fn list(&self) -> &ListModel;
}
