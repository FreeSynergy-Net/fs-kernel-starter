//! The states of an element (CV-3e, Addenda 3 and 4): told from outside as a `Ruling`, never decided by the component.
//! The words are the theme contract's (`contract.toml`, `[vocabulary] states`, WAI-ARIA 1.2 first).
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern.

mod decided;
mod has_state;
mod reason;
mod states;

pub use decided::{Aspect, Decided};
pub use has_state::HasState;
pub use reason::{Allowed, Reason};
pub use states::{Holding, Interaction, Presence, StateName, States};
