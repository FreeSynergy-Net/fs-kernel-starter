//! The profiles a package brings with it.
//!
//! Pattern: Strategy (port) - read only by its type: there is no way to write through it, so nothing that runs under one of
//! these profiles can change them through the store. A source that is a FILE (later `tests`) must also be closed to the run
//! by where the run is allowed to write; this port cannot do that.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Node;

/// Where the shipped profiles of one subject come from.
pub trait ShippedProfiles: Send + Sync {
    /// One node per profile: kind `Profile`, id = the name.
    ///
    /// # Errors
    /// `unavailable`: the place cannot be read; the store then offers no profile of the subject.
    fn read(&self) -> Result<Vec<Node>, Refusal>;
}

/// A subject that brings no profile.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoShipped;

impl ShippedProfiles for NoShipped {
    fn read(&self) -> Result<Vec<Node>, Refusal> {
        Ok(Vec::new())
    }
}
