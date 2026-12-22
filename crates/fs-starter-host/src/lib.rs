//! `fs-starter-host`: the host. It opens the window of a program from its description (`--description PATH`, a PATH with a slash, or the name of an installed program: a
//! blueprint folder with `scaffold.toml`, a folder with `forms/*.toml`, or one file), without building the program. It has no
//! program name of its own and no special case (a call as `fs-<name>` is `--program <name>`, `invoked_as.rs`); every word it does not know is handed to `fs-forms-run`, which owns the window.
//!
//! The single instance is built, per program (`instance.rs`, ADR 0097): a second start hands its words to the running window, but never
//! to one of a replaced program file (`slots.rs`, Linux).
//! `--new-instance` opens a further window on its own endpoint (`slots.rs`).
//! The MCP switch is built (`McpOff`, see `shell.rs`: MCP is off) and the start hooks run (a no-op until `fs-update` is bound). What the
//! starter shell of this crate's sibling `fs-starter` will add (session, update, help, MCP entry) is
//! NOT built here: it is named once on stderr with the code `skeleton-part-pending`.
//!
//! Pattern: Facade: this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// a build without the way `process` keeps its helpers compiled: they are not called there
#![cfg_attr(not(feature = "process"), allow(dead_code))]

pub mod app_settings;
mod check_one;
mod check_program;
mod check_report;
mod check_shipped;
mod check_sources;
mod check_system;
pub mod env_defaults;
mod first_start;
mod frontend_alias;
mod frontend_apply;
mod frontend_choice;
pub mod frontend_read;
mod gpu;
#[cfg(target_os = "linux")]
mod holder;
mod host;
mod host_sources;
mod identity;
pub mod instance;
mod invoked_as;
mod layouts;
mod list_commands;
mod list_refusals;
pub mod look;
mod look_apply;
pub mod look_read;
pub mod look_registry;
#[cfg(feature = "mcp")]
pub mod mcp_adapters;
mod mcp_wiring;
mod modules_dir;
mod notice;
pub mod open_setting;
mod open_setting_waiting;
mod own_keys;
mod package;
mod pending;
mod plan_gate;
mod program_arg;
mod registered;
pub mod registry;
#[cfg(feature = "linked")]
mod run_linked;
mod service_log;
pub mod settings_port;
pub mod settings_window;
mod shell;
pub mod slots;
pub mod sources;
mod state_place;
pub mod update;
mod window_run;

pub use first_start::Seat;
pub use host::{HELP, run, version_line};
pub use invoked_as::{run_as, run_as_in};
pub use package::{FrontendRef, Package, line as package_line, read as read_package};
pub use pending::{CODE, PENDING, note};
pub use registered::{
    Keeper, KeepsNothing, NoSettings, Registered, RunWatch, ServiceCheck, SettingsStart,
    UncheckedServices, Unwatched,
};
#[cfg(feature = "linked")]
pub use run_linked::run_linked;
pub use shell::NoopHook;
#[cfg(feature = "linked")]
pub use sources::LinkedModules;
pub use update::ACTIVE_CODE;
