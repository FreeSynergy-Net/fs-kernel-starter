//! The data sources of the host: the adapter `Sources` of `fs-forms-run` for the modules of the starter (see [`starter`]).
//!
//! Pattern: Facade (declarations and re-exports only).

mod admission;
mod anchor;
pub mod answer;
mod beat_facet;
pub(crate) use beat_facet::save_path;
mod catalog;
mod choices;
mod cold_read;
pub mod cold_wait;
mod components;
mod connect;
pub mod dates;
pub mod declared;
mod declared_types;
mod describe;
mod end;
pub mod entries;
mod fetched;
mod follow;
mod held;
mod hold_spec;
mod home;
mod home_choice;
mod host_need;
mod host_package;
mod host_probe;
mod hosted_home;
mod installed_program;
mod installer_actions;
mod invoke;
mod invoke_if;
mod invoke_once;
mod job_follow;
mod kept;
mod known;
mod known_versions;
mod level;
mod lines;
#[cfg(feature = "linked")]
mod linked;
mod links;
mod name_queue;
mod once;
mod opening;
pub mod order;
mod outdated;
pub(crate) mod outdated_words;
pub mod pages;
mod part;
mod parts;
mod patience;
pub mod probe;
#[cfg(feature = "process")]
mod process_way;
mod providers;
pub mod range;
mod ready_refresh;
mod referenced;
mod referenced_door;
mod referred_record;
mod refusal;
mod reply;
mod requires;
mod revisions;
mod run_key;
mod sample;
mod service;
mod session;
mod setting_words;
mod settings;
mod settings_writers;
mod standing;
mod starter;
mod typed_names;
pub mod types;
mod watch;
mod watch_resume;
#[cfg(all(test, unix))]
mod watch_resume_fake;
#[cfg(all(test, unix))]
mod watch_scoped_fake;
mod watch_seen;
mod watch_sink;
mod ways;
mod wire_page;
pub mod words;
mod writer;

pub use admission::{DeclaredModules, ModuleName};
pub use answer::Limits;
pub use catalog::{InstalledFolders, ModuleSource};
pub use declared::bare;
pub use declared_types::DeclaredTypes;
pub use held::HeldRecords;
pub use invoke::Written;
pub use kept::KeptServices;
pub use known::{Known, Modules};
#[cfg(feature = "linked")]
pub use linked::LinkedModules;
pub use outdated::ReplacedServices;
pub use patience::Patience;
pub use probe::Probed;
pub use ready_refresh::Waiters;
pub use referenced::{Action, Actions, ReferencedActions, Refusal};
pub(crate) use settings::SettingsGrant;
pub use standing::Standing;
pub use starter::{StarterSources, line};

#[cfg(all(test, unix))]
mod hosted_tests;
