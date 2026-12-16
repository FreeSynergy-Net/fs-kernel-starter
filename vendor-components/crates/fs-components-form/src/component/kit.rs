//! The conformance rows of the capabilities, run by the test of every implementor.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::word_name;
use crate::state::StateName;

mod renew;
mod states;
mod switch;

pub use renew::check_renew;
pub use states::{check_states, check_withheld};
pub use switch::{check_capabilities, check_switch};

word_name!(
    /// A capability by name: the field of [`Capabilities`](crate::capability::Capabilities), in kebab case (`shows-many`).
    CapabilityName
);

/// Pattern: Value Object – what a kit row found. A closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KitFault {
    /// A listed state was told and does not hold (A3.4).
    NotHeld(StateName),
    /// A state holds with another reason than the one told (A3.4).
    ReasonLost(StateName),
    /// A switch of component changed the shared view state (A2.5).
    ViewChanged,
    /// What the element reports is not what it implements.
    CapabilitiesWrong,
    /// A capability does not read back what the last read said, or lost view state over it (A6.1).
    NotRenewed(CapabilityName),
    /// The state holds and a draft was written all the same.
    NotRefused(StateName),
}
