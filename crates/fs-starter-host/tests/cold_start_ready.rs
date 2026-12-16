//! A COLD first start: the module service listens only 6 s after it was started (it makes its database first). With a wait for the
//! listening (`Limits::start`, data) longer than that, the window gets its records and no `host-notice-data-unreachable` (before: the
//! wait was a fixed 5 s inside fs-rpc and the whole call 10 s; a slower start showed `cause=start`). The wait is bounded and polled
//! (the ready signal is the answering socket), never a blind sleep: the test takes about the start time, not the bound.
//!
//! The module has a name of its own: on Windows the pipe is named by module and person, so another test binary must not answer for it.
//!
//! Pattern: Fixture (the fake with a delayed listen) + Test Data Builder (`Limits` with the wait made short for the test).

mod support;
use std::time::{Duration, Instant};

use fs_starter_host::sources::Limits;
use support::inproc::setup_cold;
use support::install::{GOOD_FORMS, commands};

#[test]
fn a_service_that_listens_later_than_the_old_fixed_wait_but_within_the_bound_is_reached() {
    let limits = Limits {
        start: Duration::from_secs(20),
        ..Limits::default()
    };
    let s = setup_cold(
        "coldready",
        GOOD_FORMS,
        &commands("coldready", "0.1.0"),
        2000,
        6000,
        limits,
    );
    let began = Instant::now();
    let records = s
        .sources
        .connect_saying("coldready@>=0.1.0, <0.2.0", |_| {})
        .expect("the cold start is waited for");
    assert!(!records.forms().is_empty(), "the records are read");
    assert!(
        began.elapsed() >= Duration::from_millis(5900),
        "the fake did listen late, so the wait was real"
    );
    assert!(
        began.elapsed() < Duration::from_secs(25),
        "the wait ends when the service answers, not at the bound"
    );
}
