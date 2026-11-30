//! A one-time run (`ending_what_it_started`) ends the services it started for the `requires` of its module (`EndOnDrop` of `bring_up`). Its own
//! test file: the fake service ends by itself after `FAKE_IDLE_MS` without a connection, set ONCE per test binary (60 s here), so that
//! only the guards can end the services within the test; `setup_many` refuses another idle time.
//!
//! Mutant: `bring_up` without `EndOnDrop` (`let end = None`) = red in a normal run of this file.

mod support;
use support::inproc::is_up;
use support::requires::{all, gone, module, need, window_with};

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
    assert!(is_up(&s.socket_of("pe3")));
    drop(w);
    // the idle time is a minute for the whole binary: only the guards can have ended them
    assert!(
        gone(&s, "ev3") && gone(&s, "pe3"),
        "a started service stayed up"
    );
}
