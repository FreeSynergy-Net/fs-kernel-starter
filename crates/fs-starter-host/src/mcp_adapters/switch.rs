//! The `Switch` port over the human-only setting `fs.mcp.enabled` (default OFF), and the starter's `McpSwitch` over the same reader: the host
//! reads it the way it reads its other settings (the settings service of the person, `open_setting::open_settings`), never from a file.
//! Fail closed: a service that is not there, a key that is not declared or a value that is not a flag is OFF.
//!
//! Pattern: Adapter + Null Object (no answer = off) over a reader port [`McpFlag`], so the rule is tested without a service.

use fs_connection_mcp::Switch;
use fs_rpc::SingleTimes;
use fs_settings::{ProgramName, Settings, Value};
use fs_starter::{MCP_ENABLED, McpSwitch, StarterSettings};

use crate::open_setting::{SOCKET_PROGRAM, catalog, open_settings, system_bin};

/// Where the value of `fs.mcp.enabled` comes from.
pub trait McpFlag {
    /// `Some(value)` when the setting answered, `None` when it could not be read.
    fn flag(&self) -> Option<bool>;
}

/// The value of `fs.mcp.enabled` in opened settings; only a stored or default `Flag(true)` is on.
#[must_use]
pub fn flag_in(settings: &Settings) -> Option<bool> {
    let key = StarterSettings::key(MCP_ENABLED).ok()?;
    match settings.get(&key)?.value {
        Value::Flag(on) => Some(on),
        _ => None,
    }
}

/// The settings service of this person (started when installed and not running, as for the window).
#[derive(Clone, Copy, Debug, Default)]
pub struct ServiceFlag;

impl McpFlag for ServiceFlag {
    fn flag(&self) -> Option<bool> {
        let program = ProgramName::new("starter").ok()?;
        let socket = fs_rpc::default_socket(SOCKET_PROGRAM)?;
        let running = std::env::current_exe().ok()?;
        let settings = open_settings(
            &program,
            catalog().ok()?,
            &socket,
            &running,
            system_bin(),
            &SingleTimes::default(),
        )
        .ok()?;
        flag_in(&settings)
    }
}

/// The switch of the bridge and of the starter: on only when the reader answers `true`.
#[derive(Clone, Debug, Default)]
pub struct SettingsSwitch<F: McpFlag>(F);

impl<F: McpFlag> SettingsSwitch<F> {
    /// A switch over `reader`.
    #[must_use]
    pub fn over(reader: F) -> Self {
        Self(reader)
    }
}

impl<F: McpFlag + Send + Sync> Switch for SettingsSwitch<F> {
    fn is_on(&self) -> bool {
        self.0.flag() == Some(true)
    }
}

impl<F: McpFlag> McpSwitch for SettingsSwitch<F> {
    fn enabled(&self) -> bool {
        self.0.flag() == Some(true)
    }
}
