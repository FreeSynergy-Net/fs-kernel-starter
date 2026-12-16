//! A set of named children as it is SHOWN: the looks, and the edge the names stand on. The neutral half (the names and the choice)
//! is `fs_components_core::named_children`.
//!
//! Pattern: Strategy in a Registry — one object per look behind [`NamedChildrenLook`], found by the word of the setting `look` in
//! the ONE registry type; [`TabsLook`] is the first and the default. A new look is a new object and one line in [`looks`].
//! The caller (the host of a frame) draws the children; the look decides where the names stand and how large a child is.

mod edge;
mod look;
mod tabs_look;

pub use edge::Edge;
pub use fs_components_core::named_children::{Named, NamedChildren};
pub use fs_kernel_registry::{Keyed, Registry};
pub use look::{
    DEFAULT, MountedLook, NamedChildrenLook, Panel, Resolved, UNKNOWN_LOOK, looks, resolve,
};
pub use tabs_look::{LIST_HEIGHT, LIST_WIDTH, TabsLook};
