//! The data sources of the host: the adapter `Sources` of `fs-forms-run` for the modules of the starter (see [`starter`]).
//!
//! Pattern: Facade (declarations and re-exports only).

pub mod answer;
mod connect;
pub mod dates;
pub mod declared;
mod describe;
mod end;
pub mod entries;
mod follow;
mod held;
mod hold_spec;
mod invoke;
mod kept;
mod known;
mod known_versions;
mod level;
mod lines;
mod links;
pub mod order;
mod outdated;
pub(crate) mod outdated_words;
pub mod pages;
mod part;
mod parts;
pub mod probe;
mod process_way;
pub mod range;
mod refusal;
mod reply;
mod requires;
mod run_key;
mod sample;
mod service;
mod session;
mod settings;
mod starter;
pub mod types;
mod watch;
mod watch_resume;
#[cfg(all(test, unix))]
mod watch_resume_fake;
mod watch_seen;
mod watch_sink;
mod ways;
pub mod words;
mod writer;

pub use answer::Limits;
pub use declared::bare;
pub use held::HeldRecords;
pub use invoke::Written;
pub use kept::KeptServices;
pub use known::{Known, Modules};
pub use outdated::ReplacedServices;
pub use probe::Probed;
pub use settings::{Say, SettingsHost};
pub use starter::{StarterSources, line};
