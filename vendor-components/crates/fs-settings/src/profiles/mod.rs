//! The ONE store of the kind `Profile` and its subjects `settings` and `run`.
//!
//! Pattern: Facade ([`ProfileStore`]) over a Repository ([`ProfileRecords`]) and a Registry of Strategy objects
//! (`fs_interfaces::object::ProfileSubject`). A new use of profiles is a new subject object, never an arm here.

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

mod commands;
mod locks;
mod memory;
mod name;
mod records;
mod report;
mod run;
mod settings_subject;
mod shipped;
mod store;
mod write;

pub use locks::{LockProfiles, NoProfileLocks};
pub use memory::MemoryRecords;
pub use records::ProfileRecords;
pub use report::{Offered, ProfileReport, ReportCause};
pub use run::RunSubject;
pub use settings_subject::SettingsSubject;
pub use shipped::{NoShipped, ShippedProfiles};
pub use store::{KIND, ProfileStore};
