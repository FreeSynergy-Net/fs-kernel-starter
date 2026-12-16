//! The component base of every list kind: the trait `List`, its model and its catalog entry (H-1, package W1).
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern. The mount (`mount.rs`, `mounted.rs`, W2) and the binding to the form `rows` (`binding.rs`, W3)
//! are here; the adapters of the old views (W4: table, `tree_view`; `legacy_rows.rs`) read their rows through the binding; the grid (W4c) follows.

mod binding;
mod component;
mod draw;
pub mod form_view;
mod item;
mod keys;
mod legacy_rows;
mod model;
mod more;
mod more_host;
mod mount;
mod mounted;
mod pages;
mod part;
mod problem;
mod refused;
mod rows_model;
mod shaped;
mod widget;
mod window;

pub use binding::ListBinding;
pub use component::ListComponent;
pub use item::ListItem;
pub use model::ListModel;
pub use more::{MoreAsked, NobodyAsked};
pub use more_host::WorkerAsk;
pub use pages::{NoPages, RowPages};
pub use part::PartSpec;
pub use problem::ListProblem;
pub use refused::RowsRefused;
pub use shaped::ListShaped;
pub use widget::{List, MountedList};
