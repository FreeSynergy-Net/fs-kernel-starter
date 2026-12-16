//! A live area lives as long as its element on screen: what its view holds goes with it, and an
//! open one keeps drawing.
//!
//! Tests: Blinc's render tree without a window; a `Drop`-free probe (`Weak`) of what the view holds.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blinc_core::reactive::global_graph;
use blinc_core::{BlincContextState, HookState};
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::RenderTree;
use fs_components_core::live::{Live, set_min_gap_ms};

fn runtime() -> MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    set_min_gap_ms(0);
    if !BlincContextState::is_initialized() {
        BlincContextState::init(
            global_graph(),
            Arc::new(Mutex::new(HookState::new())),
            Arc::new(AtomicBool::new(false)),
        );
    }
    blinc_core::reactive::set_stateful_deps_notifier(|ids| {
        blinc_layout::check_stateful_deps(ids);
    });
    guard
}

/// A panel as a program mounts one: the view holds the panel's records strongly.
fn panel(live: Live, records: &Arc<AtomicUsize>) -> Div {
    let records = Arc::clone(records);
    live.view("panel", move || {
        let n = records.load(Ordering::SeqCst);
        div().child(div().id(format!("row-{n}")))
    })
}

fn shows(tree: &RenderTree, n: usize) -> bool {
    tree.query_by_id(&format!("row-{n}")).is_some()
}

fn redraw(tree: &mut RenderTree, live: Live) {
    live.refresh_now();
    tree.process_pending_subtree_rebuilds();
    tree.compute_layout(200.0, 200.0);
}

#[test]
fn a_closed_panel_is_dropped() {
    let _one = runtime();
    let (live, records) = (Live::new(), Arc::new(AtomicUsize::new(1)));
    let probe = Arc::downgrade(&records);
    let mut tree = {
        let element = div().child(panel(live, &records));
        RenderTree::from_element(&element)
    };
    redraw(&mut tree, live);
    drop(records);
    assert!(
        probe.upgrade().is_some(),
        "the open panel holds its records"
    );
    drop(tree);
    assert!(probe.upgrade().is_none(), "the closed panel is still held");
}

#[test]
fn a_panel_taken_out_of_a_window_is_dropped() {
    let _one = runtime();
    let (live, records) = (Live::new(), Arc::new(AtomicUsize::new(1)));
    let probe = Arc::downgrade(&records);
    let mut tree = RenderTree::from_element(&div().child(panel(live, &records)));
    drop(records);
    tree.incremental_update(&div());
    assert!(probe.upgrade().is_none(), "the removed panel is still held");
}

#[test]
fn an_open_panel_never_goes_blank() {
    let _one = runtime();
    let (live, records) = (Live::new(), Arc::new(AtomicUsize::new(1)));
    // the element and the handle are gone after the first build: only the window holds the panel
    let mut tree = RenderTree::from_element(&div().child(panel(live, &records)));
    tree.compute_layout(200.0, 200.0);
    for n in 2..5 {
        records.store(n, Ordering::SeqCst);
        redraw(&mut tree, live);
        assert!(shows(&tree, n), "blank or stale after a refresh: {n}");
    }
    // the window builds the same again (Blinc then keeps the old nodes), then something else around it
    tree.incremental_update(&div().child(panel(live, &records)));
    records.store(5, Ordering::SeqCst);
    redraw(&mut tree, live);
    assert!(shows(&tree, 5), "blank after an unchanged rebuild");
    tree.incremental_update(&div().w(100.0).child(panel(live, &records)).child(div()));
    for n in 6..8 {
        records.store(n, Ordering::SeqCst);
        redraw(&mut tree, live);
        assert!(shows(&tree, n), "blank after the window changed: {n}");
    }
}

#[test]
fn an_area_inside_an_area_stays_and_goes_with_it() {
    let _one = runtime();
    let (outer, inner) = (Live::new(), Live::new());
    let records = Arc::new(AtomicUsize::new(1));
    let probe = Arc::downgrade(&records);
    let held = Arc::clone(&records);
    // the outer view returns the inner area itself, so Blinc merges the two elements
    let element = outer.view("outer", move || panel(inner, &held));
    let mut tree = RenderTree::from_element(&div().child(element));
    tree.compute_layout(200.0, 200.0);
    redraw(&mut tree, outer);
    for n in 2..5 {
        records.store(n, Ordering::SeqCst);
        redraw(&mut tree, inner);
        assert!(shows(&tree, n), "inner area blank: {n}");
    }
    drop(records);
    drop(tree);
    assert!(probe.upgrade().is_none(), "nested panel still held");
}
