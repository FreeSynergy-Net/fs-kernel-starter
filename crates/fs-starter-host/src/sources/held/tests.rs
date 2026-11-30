//! Tests of the hold: the lines of its events and its waits.
//!
//! Pattern: none - tests of two small functions.

use super::super::answer::Limits;
use super::super::hold_spec::{event_line, times};
use fs_rpc::{HoldEvent, ReconnectTimes, RpcError, RpcErrorCode};

#[test]
fn each_event_says_its_own_line_and_the_resync_is_told_apart() {
    let at = |resync_needed| HoldEvent::Attached {
        attempt: 1,
        resync_needed,
    };
    let line = |e: &HoldEvent| event_line("groups", e).unwrap();
    assert_eq!(line(&at(false)), "fs-starter: hold module=groups attached");
    assert_eq!(
        line(&at(true)),
        "fs-starter: hold module=groups attached resync"
    );
    assert_eq!(
        line(&HoldEvent::Detached),
        "fs-starter: hold module=groups detached"
    );
    let gave = HoldEvent::GaveUp {
        error: RpcError::new(RpcErrorCode::Unimplemented),
    };
    assert_eq!(
        line(&gave),
        "fs-starter: hold module=groups gave-up error=unimplemented"
    );
}

#[test]
fn the_hold_never_waits_longer_than_a_read() {
    let t = times(&Limits::default());
    assert!(t.attempt + t.give_up < Limits::default().time);
    assert_eq!(t.ping, ReconnectTimes::default().ping);
}
