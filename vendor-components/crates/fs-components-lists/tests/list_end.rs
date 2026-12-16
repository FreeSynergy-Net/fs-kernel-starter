//! The end of the window (K-list-3) and a slow source (K-list-6): one ask per load state, frames never stop.
//!
//! Pattern: Test Spy (see `common`).

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_components_form::capability::{Done, Told};
use fs_components_form::component::Room;
use fs_components_form::key::{Key, KeyEvent};
use fs_components_form::load_state::Load;
use fs_components_lists::list::List;

use common::*;

/// Room for two rows: the window shows two of three known items.
const TWO_ROWS: Room = Room {
    width: 200.0,
    height: 64.0,
};

#[test]
fn k_list_3_the_end_of_the_window_asks_once_and_nothing_after_done() {
    let asked: Arc<Asked> = Arc::default();
    let handle = list(&asked, pair(0)).mount_list(model(&["a", "b", "c"]), ctx());
    let _ = handle.build(TWO_ROWS);
    assert_eq!(asked.0.load(Ordering::SeqCst), 0, "the end is not in view");
    let _ = handle.key(KeyEvent::new(Key::End));
    let _ = handle.build(TWO_ROWS);
    let _ = handle.build(TWO_ROWS);
    assert_eq!(asked.0.load(Ordering::SeqCst), 1, "asked once, then NotYet");
    // the host loads a page on its worker and tells the new listing: a new state, a new ask
    assert_eq!(handle.load_more(), Told::Yes(Done::Changed));
    let _ = handle.refresh_model(model(&["a", "b", "c", "d"]));
    let _ = handle.build(TWO_ROWS);
    let _ = handle.key(KeyEvent::new(Key::End));
    let _ = handle.build(TWO_ROWS);
    assert_eq!(asked.0.load(Ordering::SeqCst), 2);
    assert_eq!(handle.load_more(), Told::Yes(Done::Changed));
    assert_eq!(handle.paging().load(), Load::Ready);
    let _ = handle.build(TWO_ROWS);
    assert_eq!(asked.0.load(Ordering::SeqCst), 2, "nothing after Done");
    assert_eq!(handle.load_more(), Told::Yes(Done::Unchanged));
}

#[test]
fn k_list_6_a_slow_source_never_stops_the_frames_and_a_second_request_is_not_yet() {
    let asked: Arc<Asked> = Arc::default();
    let source = pair_of(300, &asked);
    let handle = list(&asked, source.clone()).mount_list(model(&["a", "b", "c"]), ctx());
    let finished = AtomicBool::new(false);
    let mut frames = 0;
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let _ = handle.load_more();
            finished.store(true, Ordering::SeqCst);
        });
        while !source.entered.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        assert!(
            matches!(handle.load_more(), Told::NotYet(_)),
            "a page is under way"
        );
        while !finished.load(Ordering::SeqCst) {
            let _ = handle.build(Room {
                width: 200.0,
                height: 96.0,
            });
            frames += 1;
        }
    });
    assert!(frames > 1, "frames kept coming while the page was read");
    assert_eq!(
        source.asked_at_end.load(Ordering::SeqCst),
        1,
        "one request while the page was read, the rest NotYet"
    );
}
