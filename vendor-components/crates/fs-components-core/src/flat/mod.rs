//! The flat (2D) family (CV-3b): the common base of `fs_components_form::component` extended with a Blinc output.
//!
//! `BlincFormView`/`BlincMounted` ([`crate::form_view`]) stay until the components move (CV-6); [`FormBinding`] replaces them.
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern.

mod binding;
mod component;
mod grains;

pub use binding::{BindRefused, FormBinding, MountedForm};
pub use component::{FlatComponent, FlatCtx, MountedFlat, MountedFlatValue, ValueOnFlat};
pub use grains::{Frame, MountedModel, Placed, Primitive, Widget, Workbench};
