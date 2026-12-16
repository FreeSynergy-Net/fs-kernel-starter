//! Where stored profiles are kept.
//!
//! Pattern: Repository (port) - plain keeping, NO rules: every rule (who may write, shipped names, checks, locks) is in
//! [`super::ProfileStore`], which is the only caller. Never hand an implementation to anything that serves a connection.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Node;

/// The records of the kind `Profile`, by subject; `Node::id` is the name. Shipped profiles are never kept here.
pub trait ProfileRecords: Send + Sync {
    /// The current records of `subject`.
    ///
    /// # Errors
    /// `unavailable`.
    fn list(&self, subject: &str) -> Result<Vec<Node>, Refusal>;

    /// What `name` held before its last `put` or `remove`.
    ///
    /// # Errors
    /// `unavailable`.
    fn earlier(&self, subject: &str, name: &str) -> Result<Option<Node>, Refusal>;

    /// Keeps `profile` under its id; the content before stays readable as [`Self::earlier`].
    ///
    /// # Errors
    /// `unavailable`: nothing changed.
    fn put(&self, subject: &str, profile: Node) -> Result<(), Refusal>;

    /// Removes `name`; its content stays readable as [`Self::earlier`].
    ///
    /// # Errors
    /// `unavailable`: nothing changed.
    fn remove(&self, subject: &str, name: &str) -> Result<(), Refusal>;

    /// The reason of the instance's lock on `name`, if it is locked.
    ///
    /// # Errors
    /// `unavailable`.
    fn lock_of(&self, subject: &str, name: &str) -> Result<Option<String>, Refusal>;

    /// Sets (`Some` reason) or lifts the lock.
    ///
    /// # Errors
    /// `bad-arguments` (400): a `Some` reason that is blank (empty after `str::trim`: blanks, tabs, line breaks);
    /// `unavailable`. Nothing changed either way.
    fn set_lock(&self, subject: &str, name: &str, reason: Option<&str>) -> Result<(), Refusal>;
}
