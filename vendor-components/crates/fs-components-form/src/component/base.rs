//! What every component and every mounted component is.
//!
//! Pattern: Template Method – identity and lifecycle are the same for both families, only mounting and output differ.
//! Deviation: Rust has no base class, so the steps are traits the families extend.

use fs_types::value_kind::ValueKindName;

use super::{CommandSlot, ComponentName, ComponentRole, ShownValue, ViewState};
use crate::capability::{Capabilities, Told};

/// Pattern: Value Object – a family. A closed set of two, read in ONE place (the catalog).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// Two dimensions: elements.
    Flat,
    /// Three dimensions: scene nodes.
    Scene,
}

/// Pattern: Value Object – one value kind in one role.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Serves {
    /// The value kind.
    pub kind: ValueKindName,
    /// The role in the family.
    pub role: ComponentRole,
}

/// Pattern: Template Method – the catalog entry that makes mounted components: identity, served kinds and commands. It holds
/// no state of a shown instance, never knows a form and never knows a module.
pub trait Component: Send + Sync {
    /// The catalog entry.
    fn name(&self) -> &ComponentName;

    /// The families it IS a kind of: one, or both (Addendum 2 §A2.1).
    fn families(&self) -> &[Family];

    /// Value kind × role, from the catalog data (a kit holds both equal).
    fn serves(&self) -> &[Serves];

    /// What it can send.
    fn commands(&self) -> &[CommandSlot];
}

/// Pattern: Template Method – the lifecycle of one shown instance, the same for both families: the handle over a rebuild.
/// States and capabilities hang here, not on [`Component`]: two places showing the same component share nothing.
pub trait Mounted: Send + Sync {
    /// Leave: give back what it holds.
    fn retire(&self) {}

    /// What it can do (Extension Object).
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities::NONE
    }

    /// View state only this component has (column widths, the zoom of one look).
    fn parked(&self) -> ViewState {
        ViewState::EMPTY
    }

    /// Take back what [`parked`](Mounted::parked) gave.
    fn unpark(&self, _view: &ViewState) -> Told {
        Told::Nothing
    }
}

/// Pattern: Template Method – a mounted component that shows ONE value and can be told it again.
pub trait MountedValue: Mounted {
    /// The module's value, told again after a change.
    fn refresh(&self, value: ShownValue) -> Told;
}
