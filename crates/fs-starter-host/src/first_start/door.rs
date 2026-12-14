//! The door to the module person, as the first start needs it: is `me` there, and make it. The real door talks to the service; the
//! tests use a fake.
//!
//! Pattern: Port (the first start tells the door what it wants and gets a yes, a no or a code; it never reads the store itself).

use fs_forms_run::Coded;

use super::birth::Birth;

/// Whether the person of this installation is set up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The module person is not installed: there is nobody to set up, nothing to do.
    NoModule,
    /// The form `me` shows a person.
    Present,
    /// The form `me` is empty (no refusal): the person is not set up yet.
    Missing,
}

/// The record `me.create` answered with (the id of the person).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Born(pub String);

/// The door to the module person.
pub trait PersonDoor {
    /// Whether `me` is there.
    ///
    /// # Errors
    /// The code of a service that cannot be reached or read.
    fn anchor(&self) -> Result<Anchor, Coded>;

    /// Make `me` (the command `me.create` with the consent of `birth`).
    ///
    /// # Errors
    /// The code of the refusal or of the failed call.
    fn birth(&self, birth: &Birth) -> Result<Born, Coded>;
}
