//! The one rule that meets what the list knows and what it draws: at the end of the window, ask for more.
//!
//! Pattern: Port (`MoreAsked`, with a Null Object) + State (the open request) – the list never reads on the draw thread (R1):
//! it TELLS the host "more, please"; the host runs [`Paging::load_more`] on its own worker and tells the new `Listing`.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_form::capability::{Done, Paging, Told};
use fs_components_form::load_state::Load;
use fs_kernel_decision::{NeedKey, Needed, Pending};

/// Pattern: Port – where the list tells the host that its window reached the last known item and more is wanted. The host
/// answers by loading a page off the draw thread (`Paging::load_more`) and telling the new `Listing` (`renew`).
pub trait MoreAsked: Send + Sync {
    /// More items are wanted.
    fn asked(&self);
}

/// Pattern: Null Object – nobody listens; the list is a fixed set.
#[derive(Clone, Copy, Debug, Default)]
pub struct NobodyAsked;

impl MoreAsked for NobodyAsked {
    fn asked(&self) {}
}

/// Pattern: State – the request that is open, if any: told once per state of the loading. A request stays open while the load
/// state is the one it was made in; a page that arrived changes it (more items, or the end), so the next end of the window may
/// ask again. A source that answers a page with no items and a next cursor never reopens it (a fault of that source).
pub(super) struct EndRule {
    port: Arc<dyn MoreAsked>,
    open: Mutex<Option<Load>>,
}

impl EndRule {
    pub(super) fn new(port: Arc<dyn MoreAsked>) -> Self {
        Self {
            port,
            open: Mutex::new(None),
        }
    }

    /// The window is at the last known item: ask the host, once. `Nothing` = the set is all there (or failed), nothing to ask;
    /// `NotYet` = asked already and the answer is not here.
    pub(super) fn reached(&self, paging: &Paging) -> Told {
        let load = paging.load();
        if !matches!(load, Load::Loading | Load::Partial { .. }) {
            return Told::Nothing;
        }
        {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            if open.as_ref() == Some(&load) {
                return Told::NotYet(Pending::missing(Needed::of(NeedKey::fixed("page.loaded"))));
            }
            *open = Some(load);
        }
        self.port.asked();
        Told::Yes(Done::Changed)
    }
}
