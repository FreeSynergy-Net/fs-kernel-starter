//! What the store offers of one subject, and what it must say beside it.
//!
//! Pattern: Value Object. Nothing that is left out is left out silently. Codes, not sentences (ADR 0057).

use fs_interfaces::object::Node;

/// Why a profile is not offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReportCause {
    /// A stored record has the name of a shipped profile: the shipped one wins; a person renames the stored one.
    Shadowed,
    /// A shipped profile fails the check of its subject, or its name is no profile name or is shipped twice.
    ShippedInvalid,
    /// A stored record fails the check of its subject.
    StoredInvalid,
}

/// One profile that is not offered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileReport {
    /// The name.
    pub name: String,
    /// Why.
    pub cause: ReportCause,
}

/// The profiles of one subject.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offered {
    /// The shipped ones, read from the subject (never copied into the records).
    pub shipped: Vec<Node>,
    /// The stored ones.
    pub stored: Vec<Node>,
    /// What is not offered.
    pub reports: Vec<ProfileReport>,
}
