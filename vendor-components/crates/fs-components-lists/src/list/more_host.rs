//! The host side of "more, please": a worker that loads the next page and tells the list again.
//!
//! Pattern: Port adapter (`MoreAsked` implemented) + Observer target – never runs on the draw thread (R1): `asked` starts a worker
//! that runs [`Paging::load_more`](fs_components_form::capability::Paging::load_more), and when a page came reads the form again
//! (`DrawCtx::reread`) and tells the new model, so the keys reach the selection (A6.1).

use std::sync::{Arc, Mutex, PoisonError, Weak};

use fs_components_form::capability::{Done, Told};

use super::MoreAsked;
use super::binding::Rows;

/// Pattern: Port adapter – the host's answer to `MoreAsked`: load on a worker, then refresh. It holds the list WEAK (the list
/// holds it strong through its entry): a list that is gone is not loaded for.
#[derive(Default)]
pub struct WorkerAsk {
    target: Mutex<Weak<Rows>>,
}

impl WorkerAsk {
    /// The list to load for (set once after the mount; the handle does not exist before).
    pub(super) fn attach(&self, rows: &Arc<Rows>) {
        *self.target.lock().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(rows);
    }
}

impl MoreAsked for WorkerAsk {
    fn asked(&self) {
        let target = self
            .target
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        // A failed spawn leaves the request open (the list asks again when its load state changes); nothing to do here.
        let _worker = std::thread::Builder::new()
            .name("list-more".to_owned())
            .spawn(move || {
                let Some(rows) = target.upgrade() else {
                    return;
                };
                if matches!(rows.load_more(), Told::Yes(Done::Changed)) {
                    let _told = rows.reread();
                }
            });
    }
}
