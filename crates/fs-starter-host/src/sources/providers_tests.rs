//! What a window keeps of a failed module.
//!
//! Pattern: Characterization test of the one function that makes the stable code.

use super::*;

#[test]
fn the_failure_a_window_keeps_has_no_raw_cause_and_no_foreign_code() {
    let planning = ModuleName::of_range("planning@>=0.1.0");
    let raw = Coded::new("host-notice-data-unreachable")
        .with("cause", "/home/x/secret.sock: permission denied")
        .with("reason", "text of a service")
        .with("status", "500");
    let kept = stable(&planning, &raw);
    assert_eq!(kept, Coded::new(UNREACHABLE).with("contract", "planning"));
    // a code that is not on the host's own list (a service's word) is not passed on
    let foreign = Coded::new("host-notice-<anything a service says>");
    assert_eq!(stable(&planning, &foreign).code, UNREACHABLE);
    let old = Coded::new(TOO_OLD).with("cause", "x");
    assert_eq!(
        stable(&planning, &old),
        Coded::new(TOO_OLD).with("contract", "planning")
    );
}
