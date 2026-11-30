//! A window starts the modules its module `requires` BEFORE the module (K6 for the window, order 8e): the calendar opens `event`, `event` needs
//! `person`; before this, only `event` was started and its data were unreachable. The modules are copies of the fake service, each takes the
//! name of its folder; every test has names of its own (one process, one runtime folder).
//!
//! Mutant: `bring_up_needs` without the loop over the chain (the requires ignored) = `a_window_brings_up_the_chain_..` and
//! `a_one_time_run_ends_what_it_started_..` are red.
#![cfg(unix)]

mod support;
use std::time::{Duration, Instant};

use fs_forms_run::Records;
use support::inproc::{InProc, setup_many};

const FORMS: &str = r#"[{"name":"cards-in-columns","version":"1.0","type":"Card","map":{"label":"title"},"fields":{"title":"text"}}]"#;

/// `commands.json` of `name` at `version`; `requires` is the JSON list of the field.
fn module(name: &str, version: &str, requires: &str) -> (String, String) {
    let text = format!(
        r#"{{"module":"{name}","version":"{version}","contract":"{name}","scope":"own-contract","requires":{requires},"commands":[{{"capability":"card.move","call":"x","access":"write","help":{{"topic":"t","text":{{"en":"e","de":"d"}}}}}}]}}"#
    );
    (name.to_owned(), text)
}

fn need(module: &str, required: bool, at_least: &str) -> String {
    format!(r#"{{"module":"{module}","required":{required},"at_least":"{at_least}"}}"#)
}

fn all(mods: &[(String, String)], idle: u32) -> InProc {
    let list: Vec<(&str, String)> = mods.iter().map(|(n, t)| (n.as_str(), t.clone())).collect();
    setup_many(&list, FORMS, idle)
}

fn window(s: &InProc, name: &str) -> fs_starter_host::sources::HeldRecords {
    s.sources
        .connect_held(&format!("{name}@>=0.1.0, <0.2.0"), |_| {})
        .expect("read and hold")
}

fn gone(s: &InProc, name: &str) -> bool {
    let until = Instant::now() + Duration::from_secs(10);
    while s.socket_of(name).exists() {
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

fn codes(w: &impl Records) -> Vec<String> {
    w.source_problems()
        .into_iter()
        .map(|(_, c)| c.code.clone())
        .collect()
}

#[test]
fn the_chain_of_a_module_is_cut_out_in_order_and_only_the_chain() {
    let s = all(
        &[
            module("ev0", "0.1.0", &format!("[{}]", need("pe0", true, "0.1.0"))),
            module("pe0", "0.1.0", &format!("[{}]", need("ba0", true, "0.1.0"))),
            module("ba0", "0.1.0", "[]"),
            module("ot0", "0.1.0", "[]"),
            module("op0", "0.1.0", "[]"),
        ],
        1000,
    );
    let (chain, findings) = s.sources.modules().needed_by("ev0");
    let names: Vec<&str> = chain.iter().map(|k| k.name.as_str()).collect();
    assert_eq!(
        names,
        ["ba0", "pe0"],
        "the deepest need first, no other module"
    );
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn a_window_brings_up_the_chain_of_its_module_and_nothing_else() {
    let s = all(
        &[
            module(
                "ev1",
                "0.1.0",
                &format!(
                    "[{},{}]",
                    need("pe1", true, "0.1.0"),
                    need("op1", false, "0.1.0")
                ),
            ),
            module("pe1", "0.1.0", &format!("[{}]", need("ba1", true, "0.1.0"))),
            module("ba1", "0.1.0", "[]"),
            module("ot1", "0.1.0", "[]"),
            module("op1", "0.1.0", "[]"),
        ],
        1000,
    );
    let w = window(&s, "ev1");
    assert!(s.socket_of("pe1").exists(), "person is not up");
    assert!(
        s.socket_of("ba1").exists(),
        "the need of the need is not up"
    );
    assert!(s.socket_of("ev1").exists());
    assert!(
        !s.socket_of("ot1").exists(),
        "a module nobody needs was started"
    );
    assert!(
        !s.socket_of("op1").exists(),
        "an optional need was forced up"
    );
    assert!(codes(&w).is_empty(), "{:?}", codes(&w));
    // the window lives: the needed modules stay up past their idle time
    std::thread::sleep(Duration::from_millis(2500));
    assert!(s.socket_of("pe1").exists() && s.socket_of("ba1").exists());
    drop(w);
    // not a one-time run: the host ends nothing, the services end by themselves after the idle time
    assert!(gone(&s, "pe1") && gone(&s, "ba1") && gone(&s, "ev1"));
}

#[test]
fn a_service_that_was_up_is_never_ended_by_a_one_time_run() {
    let s = all(
        &[
            module("ev2", "0.1.0", &format!("[{}]", need("pe2", true, "0.1.0"))),
            module("pe2", "0.1.0", "[]"),
        ],
        1000,
    );
    let before = window(&s, "pe2");
    let once = s.sources.clone().ending_what_it_started();
    let w = window_with(&once, "ev2");
    drop(w);
    assert!(
        gone(&s, "ev2"),
        "the one-time run did not end what it started"
    );
    assert!(
        s.socket_of("pe2").exists(),
        "a service that was up before was ended"
    );
    drop(before);
}

fn window_with(
    sources: &fs_starter_host::sources::StarterSources,
    name: &str,
) -> fs_starter_host::sources::HeldRecords {
    sources
        .connect_held(&format!("{name}@>=0.1.0, <0.2.0"), |_| {})
        .expect("read and hold")
}

#[test]
fn a_one_time_run_ends_what_it_started_after_the_module() {
    let s = all(
        &[
            module("ev3", "0.1.0", &format!("[{}]", need("pe3", true, "0.1.0"))),
            module("pe3", "0.1.0", "[]"),
        ],
        60_000,
    );
    let once = s.sources.clone().ending_what_it_started();
    let w = window_with(&once, "ev3");
    assert!(s.socket_of("pe3").exists());
    drop(w);
    // the idle time is a minute: only the guards can have ended them
    assert!(
        gone(&s, "ev3") && gone(&s, "pe3"),
        "a started service stayed up"
    );
}

#[test]
fn a_missing_need_is_a_notice_of_the_window_and_the_module_is_still_tried() {
    let s = all(
        &[module(
            "ev4",
            "0.1.0",
            &format!("[{}]", need("pe4", true, "0.1.0")),
        )],
        1000,
    );
    let w = window(&s, "ev4");
    assert!(
        s.socket_of("ev4").exists(),
        "the module itself is not tried"
    );
    assert_eq!(codes(&w), ["module-requires-missing"]);
}

#[test]
fn a_cycle_and_a_need_that_is_too_old_are_notices_never_silent() {
    let s = all(
        &[
            module("ev5", "0.1.0", &format!("[{}]", need("pe5", true, "0.1.0"))),
            module("pe5", "0.1.0", &format!("[{}]", need("ev5", true, "0.1.0"))),
            module("ev6", "0.1.0", &format!("[{}]", need("pe6", true, "9.0.0"))),
            module("pe6", "0.1.0", "[]"),
        ],
        1000,
    );
    let cycle = window(&s, "ev5");
    assert_eq!(codes(&cycle), ["module-requires-cycle"]);
    assert!(
        s.socket_of("ev5").exists(),
        "the module of a cycle is still tried"
    );
    let old = window(&s, "ev6");
    assert_eq!(codes(&old), ["module-requires-too-old"]);
}
