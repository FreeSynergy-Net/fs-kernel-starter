//! A refusal of another kind (`not-ready` 503: a module that is up and holds nothing yet, `forbidden` 403) is no waiting for the owner: no
//! task. Mutant: a task for every refusal or every empty page makes these red.
//!
//! Pattern: Specification over the fake module that refuses its form (`FAKE_REFUSE`).

mod support;

use fs_forms_run::Records;
use support::waiting::{module, module_name, range};

#[test]
fn a_refusal_of_another_kind_starts_no_task() {
    let (_s, sources) = module(
        "",
        &[("FAKE_REFUSE", "cards-in-columns=not-ready:503:nothing yet")],
        5_000,
    );
    // a read without a layout (the probe, a plain window) tolerates `not-ready`: empty and yellow, but it is not the notice
    assert!(sources.probe(&module_name()).is_ok());
    let w = sources.connect_held(&range(), |_| {}).expect("a window");
    assert_eq!(
        w.source_problems().len(),
        1,
        "the refusal is said as a problem of its source"
    );
    assert_eq!(sources.waiters().started(), 0);
}
