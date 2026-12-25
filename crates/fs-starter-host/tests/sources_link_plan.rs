//! The program's `fs:link` at the start of a window (LS-4a): every part is opened by the plan, into one table; a plan this build cannot
//! follow, and a required need that cannot be opened, start nothing more.

mod support;

use fs_kernel_interfaces::object::LinkPlan;
use support::inproc::is_up;
use support::requires::{all, gone, module, need, window_with};

fn chain(a: &str, b: &str) -> [(String, String); 2] {
    [
        module(a, "0.1.0", &format!("[{}]", need(b, true, "0.1.0"))),
        module(b, "0.1.0", "[]"),
    ]
}

#[test]
fn every_part_stands_in_the_table_in_the_order_it_was_opened() {
    let s = all(&chain("lev1", "lpe1"), 1000);
    let w = window_with(&s.sources, "lev1");
    assert_eq!(w.parts(), ["lpe1", "lev1"]);
    drop(w);
    assert!(gone(&s, "lpe1") && gone(&s, "lev1"));
}

#[test]
fn a_part_the_build_has_no_way_for_refuses_the_start_and_nothing_is_started() {
    let s = all(&chain("lev2", "lpe2"), 1000);
    // the module itself is the part without a way; its need alone would be fine
    let plan = LinkPlan::read("lev2=linked scene=linked").unwrap();
    let no = s
        .sources
        .clone()
        .linked_by(plan)
        .connect_held("lev2@>=0.1.0, <0.2.0", |_| {})
        .map(drop)
        .unwrap_err();
    let line = fs_starter_host::sources::line(&no);
    assert!(line.contains("no-link-way"), "{line}");
    assert!(!is_up(&s.socket_of("lpe2")) && !is_up(&s.socket_of("lev2")));
}

#[test]
fn a_required_need_that_cannot_be_opened_stops_the_start() {
    let s = all(&chain("lev3", "lpe3"), 1000);
    let need = s.sources.modules().find("lpe3").unwrap();
    std::fs::remove_file(fs_kernel_trusted_path::program_file(
        need.folder().unwrap(),
        fs_kernel_trusted_path::SERVICE_STEM,
    ))
    .unwrap();
    let got = s
        .sources
        .connect_held("lev3@>=0.1.0, <0.2.0", |_| {})
        .map(drop);
    assert_eq!(got.unwrap_err().code, "host-notice-data-unreachable");
    assert!(
        !is_up(&s.socket_of("lev3")),
        "the module was started although its need is not there"
    );
}
