//! The common base of every component, flat (2D) or scene (3D): CV-3a of CUT-component-and-value-kinds (Addendum 1).
//!
//! The families extend it where their output type lives: `fs_components_core::flat` (Blinc) and
//! `fs_kernel_components_scene::family` (scene-stage). Interfaces only: bodies follow the trait review.
//!
//! The older roots [`crate::form_view::FormView`] and [`crate::form_view::Mounted`] stay untouched until the components move
//! (CV-6): then `FormView` becomes a deprecated alias over the flat `FormBinding`.
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern.

mod base;
mod choose;
mod item_key;
mod kit;
mod names;
mod room;
mod shown;
mod view_state;

pub use base::{Component, Family, Mounted, MountedValue, Serves};
pub use choose::{ChooseComponent, ComponentChoice};
pub use item_key::ItemKey;
pub use kit::{
    CapabilityName, KitFault, check_capabilities, check_renew, check_states, check_switch,
    check_withheld,
};
pub(crate) use names::word_name;
pub use names::{BodyWord, CommandSlot, ComponentName, ComponentRole, ModeName, PlaceName};
pub use room::Room;
pub use shown::{Content, ShownPart, ShownValue};
pub use view_state::{ViewKey, ViewState};
