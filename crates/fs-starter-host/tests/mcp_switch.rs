#![cfg(feature = "mcp")]
//! The switch of the bridge: `fs.mcp.enabled` read the way the host reads its settings; OFF when absent, unreadable or not a flag (fail closed);
//! and the words `mcp` of the host binary with the feature on: switch off ends `mcp-disabled`, no `--as` is exit 2.

mod support;
use std::sync::Arc;

use fs_connection_mcp::Switch as _;
use fs_settings::{MemoryStore, NoSystem, ProgramName, Settings};
use fs_starter::{Exit, McpSwitch as _};
use fs_starter_host::mcp_adapters::{McpFlag, SettingsSwitch, flag_in};
use support::{host, text};

#[derive(Clone, Copy)]
struct Fixed(Option<bool>);
impl McpFlag for Fixed {
    fn flag(&self) -> Option<bool> {
        self.0
    }
}

#[test]
fn only_a_readable_true_switches_on() {
    for (answer, on) in [(Some(true), true), (Some(false), false), (None, false)] {
        let s = SettingsSwitch::over(Fixed(answer));
        assert_eq!(s.is_on(), on, "bridge switch for {answer:?}");
        assert_eq!(s.enabled(), on, "starter switch for {answer:?}");
    }
}

#[test]
fn the_declared_default_of_the_key_is_off() {
    let catalog = fs_starter_host::open_setting::catalog().expect("the scaffold catalog");
    let settings = Settings::open(
        ProgramName::new("starter").expect("a name"),
        catalog,
        Arc::new(MemoryStore::new()),
        Arc::new(NoSystem),
    );
    assert_eq!(flag_in(&settings), Some(false));
}

#[test]
fn with_the_switch_off_mcp_ends_with_mcp_disabled() {
    let out = host(&["mcp", "--as", "tester"], "light");
    assert_eq!(out.status.code(), Some(i32::from(Exit::FAILED.code())));
    assert!(
        text(&out.stderr).contains("mcp-disabled"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn without_as_the_exit_is_two() {
    let out = host(&["mcp"], "light");
    assert_eq!(out.status.code(), Some(i32::from(Exit::USAGE.code())));
}
