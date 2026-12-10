//! What the host does with a command it has no code for, and when it asks the settings (`host.rs`).
//!
//! Pattern: none - tests.

use super::*;

#[test]
fn a_command_this_host_does_not_build_is_said_and_ends_with_the_code_of_wrong_words() {
    // the arm `Ok(other)` of `run`: `Command` grows (`#[non_exhaustive]`), a new command is never ignored or a panic
    let line = not_built_line(&"Frobnicate");
    assert!(
        line.starts_with("fs-starter: command-not-built: "),
        "{line}"
    );
    assert!(
        line.contains("Frobnicate") && line.contains("--help"),
        "{line}"
    );
    assert_eq!(NOT_BUILT.code(), Exit::USAGE.code());
    assert_ne!(NOT_BUILT.code(), Exit::DONE.code());
}

/// A settings start that says it was asked.
struct Asked;

impl SettingsStart for Asked {
    fn open_line(&self, _: &str) -> Option<String> {
        Some("asked".into())
    }
    fn wanted(
        &self,
        _: Option<String>,
        _: &fs_settings::ProgramName,
        _: &dyn fs_components_styles::theme_registry::ThemeRegistry,
    ) -> (crate::look::Wanted, Option<String>) {
        (crate::look::Wanted::default(), None)
    }
    fn frontend(&self, _: &fs_settings::ProgramName, _: &[String]) -> Option<String> {
        None
    }
}

#[test]
fn a_plan_without_a_way_to_the_settings_asks_the_registered_settings_nothing() {
    let build = Registered::default().settings(Asked);
    for (plan, line) in [("*=linked", None), ("planning=linked", Some("asked"))] {
        let sources = StarterSources::standard().linked_by(LinkPlan::read(plan).expect("a plan"));
        let got = settings_of(&sources, &build, false).open_line("tasks");
        assert_eq!(got.as_deref(), line, "{plan}");
    }
}
