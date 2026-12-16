//! A service that listens later than the bound `Limits::start` (data, here small): the notice stays, `host-notice-data-unreachable` with
//! `cause=start`, and the window is not held for ever. Same fake as `cold_start_ready` (it listens 1.5 s after its start).
//!
//! Pattern: Fixture (the fake with a delayed listen) + Test Data Builder (`Limits` with a small wait).

mod support;
use std::time::Duration;

use fs_starter_host::sources::Limits;
use support::inproc::setup_cold;
use support::install::{GOOD_FORMS, commands};

#[test]
fn a_service_that_listens_after_the_bound_gives_the_notice_cause_start() {
    let limits = Limits {
        start: Duration::from_millis(300),
        ..Limits::default()
    };
    let s = setup_cold(
        "coldlate",
        GOOD_FORMS,
        &commands("coldlate", "0.1.0"),
        500,
        1500,
        limits,
    );
    let Err(why) = s.sources.connect_saying("coldlate@>=0.1.0, <0.2.0", |_| {}) else {
        panic!("the service was not ready within the bound: no records");
    };
    assert_eq!(why.code, "host-notice-data-unreachable", "{why:?}");
    assert!(
        format!("{why:?}").contains("start"),
        "the cause is `start`: {why:?}"
    );
}
