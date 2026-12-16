//! Security: the person's own settings profiles are written through a `Surface` only by a person outside a run.
//!
//! Pattern: Conformance test (one table of senders).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::sync::Arc;

use fs_settings::{
    Actor, MemoryStore, NoSystem, ProgramName, STYLE, SettingCode, Settings, SettingsStore,
    ShellSettings, Surface, Target, Value,
};

#[path = "support/profiles.rs"]
#[allow(dead_code)] // the store fixtures are not used here
mod support;
use support::{catalog, person, strangers};

#[test]
fn security_a_run_or_a_bot_changes_no_value_and_no_profile() {
    let store = Arc::new(MemoryStore::new());
    let settings = Settings::open(
        ProgramName::new("fs-notes").unwrap(),
        catalog(),
        store.clone(),
        Arc::new(NoSystem),
    );
    let me = person();
    let mine = Surface::of(&settings, &me);
    mine.create_profile("talk").unwrap();
    let style = ShellSettings::key(STYLE).unwrap();
    let calm = Value::Choice("calm".into());
    for (sender, who) in strangers("sealed") {
        let view = Surface::of(&settings, &who);
        let before = store.stamp();
        assert!(
            view.save(&style, Some(&calm), Target::AllPrograms).is_err(),
            "{sender}"
        );
        assert!(view.create_profile("more").is_err(), "{sender}");
        assert!(view.switch_profile(Some("talk")).is_err(), "{sender}");
        assert!(view.rename_profile("talk", "x").is_err(), "{sender}");
        assert!(view.delete_profile("talk").is_err(), "{sender}");
        assert_eq!(store.stamp(), before, "{sender}");
    }
    // a claimed actor, the person's name included, writes nothing
    for actor in [Actor::Person, Actor::Bot] {
        let view = Surface::new(&settings, actor);
        let before = store.stamp();
        let refused = [
            view.save(&style, Some(&calm), Target::AllPrograms),
            view.create_profile("more"),
            view.switch_profile(Some("talk")),
            view.rename_profile("talk", "x"),
            view.delete_profile("talk"),
        ];
        for result in refused {
            let code = result.unwrap_err().code();
            assert_eq!(code, SettingCode::NoRight, "{actor:?}");
        }
        assert_eq!(store.stamp(), before, "{actor:?}");
    }
    mine.save(&style, Some(&calm), Target::AllPrograms).unwrap();
    let own = Surface::own(&settings);
    own.save(&style, None, Target::AllPrograms).unwrap();
}
