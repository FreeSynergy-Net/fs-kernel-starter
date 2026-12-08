//! Shared by the tests of the requires of a window: a module folder with `requires`, the several-module setup and the wait for an end.
//!
//! Pattern: Fixture (Test Data Builder).

use std::time::{Duration, Instant};

use super::inproc::{InProc, is_up, setup_many};

pub const FORMS: &str = r#"[{"name":"cards-in-columns","version":"1.0","type":"Card","map":{"label":"title"},"fields":{"title":"text"}}]"#;

/// `commands.json` of `name` at `version`; `requires` is the JSON list of the field.
pub fn module(name: &str, version: &str, requires: &str) -> (String, String) {
    let text = format!(
        r#"{{"module":"{name}","version":"{version}","contract_version":"{version}","contract":"{name}","scope":"own-contract","requires":{requires},"commands":[{{"capability":"card.move","call":"x","access":"write","help":{{"topic":"t","text":{{"en":"e","de":"d"}}}}}}]}}"#
    );
    (name.to_owned(), text)
}

pub fn need(module: &str, required: bool, at_least: &str) -> String {
    format!(r#"{{"module":"{module}","required":{required},"at_least":"{at_least}"}}"#)
}

pub fn all(mods: &[(String, String)], idle: u32) -> InProc {
    let list: Vec<(&str, String)> = mods.iter().map(|(n, t)| (n.as_str(), t.clone())).collect();
    setup_many(&list, FORMS, idle)
}

pub fn gone(s: &InProc, name: &str) -> bool {
    let until = Instant::now() + Duration::from_secs(10);
    while is_up(&s.socket_of(name)) {
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

pub fn window_with(
    sources: &fs_starter_host::sources::StarterSources,
    name: &str,
) -> fs_starter_host::sources::HeldRecords {
    sources
        .connect_held(&format!("{name}@>=0.1.0, <0.2.0"), |_| {})
        .expect("read and hold")
}
