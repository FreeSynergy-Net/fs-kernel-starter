//! The trait of the list kinds and the handle of a mounted list.
//!
//! Pattern: Composite (widget kind) – see [`List`].

use fs_components_core::flat::{FlatCtx, MountedModel, Widget};
use fs_components_form::capability::{Pages, ShowsMany};

use super::ListShaped;

/// Pattern: Composite (widget kind) – items of ONE set in an order: one focus line, a visible window, load more at the end.
/// Kinds (`Table`, `Tree`, `Tiles`, `MessageList`, `Board`) extend it and program only their difference.
///
/// The capabilities are on the HANDLE ([`MountedList`]), not on the catalog entry (D1). What the list KNOWS (the keys of the
/// host's `Listing`, so `Selection`) is kept apart from what it DRAWS (a window over the known items); the one rule that meets
/// them tells the host "more, please" at the end of the window and never reads on the draw thread (D3, R1). Jumping to a key
/// that is not loaded is not supported: a search is the read door's filter. Every implementor writes
/// `mount_model(..)` as the one line `self.mount_list(..)` (a kit row holds both paths equal, R3).
pub trait List: Widget<Model: ListShaped> {
    /// Mount; the handle IS selection and paging, typed.
    fn mount_list(&self, model: Self::Model, ctx: FlatCtx) -> Box<dyn MountedList<Self::Model>>;
}

/// Pattern: Template Method (instance) – a mounted list: it can be told its model again, shows many items and loads them in
/// pages.
pub trait MountedList<M>: MountedModel<M> + ShowsMany + Pages {}

impl<M, T: MountedModel<M> + ShowsMany + Pages + ?Sized> MountedList<M> for T {}
