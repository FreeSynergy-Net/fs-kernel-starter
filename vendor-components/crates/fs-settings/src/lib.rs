//! `fs-settings`: settings as an interface of their own. Every building block (framework crate, module, theme, frontend,
//! program) DECLARES its settings, typed; a program reads the effective value through layers and is told LIVE when it
//! changes (no restart).
//!
//! Layers, lowest first ([`Layer`]): the block's default < the instance default (admin) < the system (desktop language,
//! light/dark: read, never written) < the person's general profile < the program's profile. A LOCK (any setting; who may
//! lock say the rights, `can_lock`) wins over every layer; while locked NOBODY changes the value, the locker included; it
//! is always visible with reason, who and when ([`Effective::lock`]); never silent.
//! NAMED PROFILES ("Arbeit", "Vortrag"; answer 16): one is active per device; it beats the base profiles as a whole and
//! inherits what it lacks ([`ProfileSet`], a reusable data kit, stand-in for `fs_types::profile`). A lock holds in every
//! profile. "Device" is no layer but a place: a key declared [`Place::Device`] keeps its profile values in the device
//! the device part of the store, all others in the profile part.
//!
//! Rules of the crate:
//! - Two ways to save, the two buttons of the user's word: [`Target::ThisProgram`] and [`Target::AllPrograms`]. There is
//!   no parameter that names another program: a program can never overwrite another program's settings.
//! - Typed, no JSON, no blob (ADR 0086): a store keeps primitive values only ([`Raw`]: yes/no, whole number, text).
//! - Nothing is silent: a value that does not fit its declaration, a refused lock, a broken file is a code with
//!   parameters in [`Settings::problems`], never a sentence (ADR 0057; the program words it in its MessageFormat 2 files),
//!   and the next lower layer is used.
//! - Secrets are no settings: there is no kind for them; keys, passwords and tokens belong to the vault.
//! - No AI path here: this crate acts for the program the person uses. Changing settings over MCP goes through fs-connect
//!   with the AI's own, marked actor (draft O9), never as the person.
//! - Whether an AI may take part at all is a RIGHT in fs-access (an invitation as a mode of fs-admission, with STOP AI
//!   and the consent of all), never a setting: no setting can switch it on, no lock can replace it, and an AI never holds
//!   `can_lock` (see [`GrantedLockRights`]).
//! - Every value is a default the person may change; nothing here is a fixed state.
//!
//! - A write takes the permission object [`Writable`], made only by [`Surface::writable`]: the lock ([`LockHolds`]), the
//!   program rule ([`ProgramMayOverride`]) and the value kind ([`FitsKind`]) have all said yes. The old `save` asks the
//!   same chain.
//!
//! Pattern: Strategy ([`SettingsStore`], [`SystemSource`], [`OnChange`]) + Observer (live changes) + Value objects (keys, values,
//! codes) + Specification (the write rules) + Value Object that owns its walk ([`Stack`], the order of the layers).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod access;
mod admin;
mod answer;
mod catalog_file;
mod catalog_schema;
mod choice_source;
mod codes;
#[cfg(test)]
mod decision_kit_tests;
mod declare;
mod declared_kind;
mod declared_texts;
#[cfg(feature = "xdg-files")]
mod files;
#[cfg(feature = "xdg-files")]
mod files_index;
#[cfg(feature = "xdg-files")]
mod files_write;
mod index_step;
mod known_rules;
mod layer;
mod lock;
mod log_id;
mod memory;
mod memory_instance;
mod names;
mod old_save;
mod owner_kind_of;
mod pace;
mod place;
mod preset_rule;
mod profile;
mod profile_name;
mod profiles;
mod program_rules;
mod resolve;
mod scoped_view;
mod setting_kinds;
mod setting_why;
mod settings;
mod settings_profiles;
mod stack;
mod standard;
mod store;
mod texts;
mod value;
mod view;
mod writable;
mod write_ask;
mod write_rules;

#[cfg(feature = "conformance")]
pub mod suite;

pub use access::{Actor, HistoryPage, MAX_LINES_READ, RESTRICTED_PAGE_MAX, Surface};
pub use admin::{Admin, InstanceLogEntry, InstanceStore, LockChange, Stampd, system_clock};
pub use answer::{COMMAND as SETTINGS_COMMAND, SettingsAnswer};
pub use catalog_file::CatalogFile;
pub use choice_source::ChoiceSource;
pub use codes::{SettingCode, keys};
pub use declare::{Catalog, Declaration, Declares, Place};
pub use declared_kind::DeclaredKind;
pub use declared_texts::SettingText;
#[cfg(feature = "xdg-files")]
pub use files::XdgFiles;
pub use fs_types::coded::Coded;
pub use index_step::index_step_ok;
pub use known_rules::KnownRules;
pub use layer::{Layer, Scope, Target};
pub use lock::{GrantedLockRights, Lock, LockGrant, LockRights, LockView, NoLockRights, lock_view};
pub use memory::MemoryStore;
pub use names::{GroupId, Owner, OwnerKind, ProgramName, SettingKey};
pub use owner_kind_of::{InstalledRoot, KeyPrefix, OwnerKindOf, ShippedOwnerKind, owner_kinds};
pub use pace::Pace;
pub use place::CatalogPlace;
pub use preset_rule::{PresetAsk, Shipped, ShippedReadOnly, SubjectKey};
pub use profile::ProfileSet;
pub use profile_name::{ProfileCode, ProfileName, ProfileRef};
pub use profiles::{
    KIND as PROFILE_KIND, LockProfiles, MemoryRecords, NoProfileLocks, NoShipped, Offered,
    ProfileRecords, ProfileReport, ProfileStore, ReportCause, RunSubject, SettingsSubject,
    ShippedProfiles,
};
pub use program_rules::{ProgramRule, ProgramRules};
pub use resolve::{Effective, Sources, resolve};
pub use scoped_view::{
    EntryRuling, InScope, ScopedGroup, ScopedView, SettingEntry, SettingsReader, Unasked,
};
pub use setting_why::{
    DOES_NOT_FIT, GLOBAL_ONLY, LOCKED, NO_RIGHT, NoRight, REASON_CODES, RULES_NOT_KNOWN, SHIPPED,
    SettingWhy,
};
pub use settings::{Change, OnChange, Settings};
pub use stack::{Problems, Stack};
pub use standard::{
    COMPACT, FONT, FRONTEND, LANGUAGE, REFRESH, SCHEME, STYLE, ShellSettings, WEEK_START, ZONE,
    ZOOM, person_choice,
};
pub use store::{
    Health, IndexFn, Instance, NoSystem, SettingsStore, Snapshot, Stamp, SystemSource,
};
pub use texts::{TEXT_DE, TEXT_EN, add_setting_texts};
pub use value::{Kind, Raw, Value};
#[allow(deprecated)]
pub use view::{ChoiceView, EntryKind, EntryView, GroupView, SettingsView};
pub use writable::Writable;
pub use write_ask::{NewValue, WriteAsk, WriteScope};
pub use write_rules::{
    DoesNotFit, Fit, FitsKind, GlobalOnly, LockHolds, Locked, ProgramMayOverride,
};
