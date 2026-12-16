//! `--steps` cannot reach the clipboard (card C-CLIP-1): Blinc's text fields read and write the system clipboard themselves on
//! Primary+C/X/V, so the offscreen driver must refuse Control and Meta. Whoever lets it hold them first needs a clipboard that a
//! picture run can switch off.
//!
//! Pattern: none (tests). Needs a graphics adapter and the feature `headless`; without an adapter the test says so and returns.
//! Mutant: `HeadlessDriver` accepting Control or Meta (`key_down`) or `caps().modifiers` true -> red.
#![cfg(feature = "headless")]

use blinc_recorder::Headless;
use fs_components_replay::{Code, Driver, HeadlessDriver, Key, Named};

#[test]
fn control_and_meta_are_refused_so_no_step_reaches_the_clipboard() {
    if !Headless::available() {
        eprintln!("no GPU adapter: skipped");
        return;
    }
    let mut ui = Headless::new(100, 100).expect("a surface");
    let mut driver = HeadlessDriver::new(&mut ui);
    assert!(
        !driver.caps().modifiers,
        "a plan with a modifier is refused"
    );
    for named in [Named::Control, Named::Meta] {
        let refused = driver.key_down(&Key::Named(named)).expect_err("refused");
        assert_eq!(refused.code, Code::Modifier, "{named:?}");
    }
}
