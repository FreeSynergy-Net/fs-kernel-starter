//! A window starts the modules its module `requires` BEFORE the module (K6 for the window, order 8e): the calendar opens `event`, `event` needs
//! `person`; before this, only `event` was started and its data were unreachable. The modules are copies of the fake service, each takes the
//! name of its folder; every test has names of its own (one process, one runtime folder).
//!
//! Mutant: `bring_up_needs` without the loop over the chain (the requires ignored) = `a_window_brings_up_the_chain_..` is red. The end of what
//! a one-time run started is tested in `sources_requires_once.rs` (an idle time of its own: one idle time per test file).

mod support;
use fs_starter_host::sources::order::Finding;
use std::time::Duration;

use fs_forms_run::Records;
use support::inproc::{InProc, is_up};
use support::requires::{all, gone, module, need, window_with};

fn window(s: &InProc, name: &str) -> fs_starter_host::sources::HeldRecords {
    s.sources
        .connect_held(&format!("{name}@>=0.1.0, <0.2.0"), |_| {})
        .expect("read and hold")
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
    assert!(is_up(&s.socket_of("pe1")), "person is not up");
    assert!(is_up(&s.socket_of("ba1")), "the need of the need is not up");
    assert!(is_up(&s.socket_of("ev1")));
    assert!(
        !is_up(&s.socket_of("ot1")),
        "a module nobody needs was started"
    );
    assert!(
        !is_up(&s.socket_of("op1")),
        "an optional need was forced up"
    );
    assert!(codes(&w).is_empty(), "{:?}", codes(&w));
    // the window lives: the needed modules stay up past their idle time
    std::thread::sleep(Duration::from_millis(2500));
    assert!(is_up(&s.socket_of("pe1")) && is_up(&s.socket_of("ba1")));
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
        is_up(&s.socket_of("pe2")),
        "a service that was up before was ended"
    );
    drop(before);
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
    assert!(is_up(&s.socket_of("ev4")), "the module itself is not tried");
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
        is_up(&s.socket_of("ev5")),
        "the module of a cycle is still tried"
    );
    let old = window(&s, "ev6");
    assert_eq!(codes(&old), ["module-requires-too-old"]);
}

#[test]
fn a_need_whose_catalog_has_no_contract_version_is_said_as_too_old_not_as_missing() {
    let (name, old) = module("pe7", "0.1.0", "[]");
    let old = old.replacen(r#""contract_version":"0.1.0","#, "", 1);
    let s = all(
        &[
            module("ev7", "0.1.0", &format!("[{}]", need("pe7", true, "0.1.0"))),
            (name, old),
        ],
        1000,
    );
    let (chain, findings) = s.sources.modules().needed_by("ev7");
    assert!(chain.is_empty(), "a refused module is never started");
    assert_eq!(
        findings.iter().map(Finding::line).collect::<Vec<_>>(),
        [
            "module-requires-too-old module=ev7 needs=pe7 required=true package=fs-module-pe7 action=update"
        ]
    );
    assert_eq!(codes(&window(&s, "ev7")), ["module-requires-too-old"]);
}
