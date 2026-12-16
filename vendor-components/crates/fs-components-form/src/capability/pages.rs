//! Loading a long set in pages.
//!
//! Pattern: Mixin over a State object, with a Strategy for the source – cursor, total and the position live in [`Paging`].

use std::sync::{Arc, Mutex};

use fs_kernel_decision::{NeedKey, Needed, Pending};
use fs_types::{Page, PageCursor};

use super::{Told, done, lock};
use crate::component::{ItemKey, Mounted, ViewState};
use crate::load_state::Load;

/// Pattern: Value Object – how many there are in all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Total {
    /// The source knows.
    Known(usize),
    /// It does not say.
    Unknown,
}

/// Pattern: Strategy – where the pages of a set come from.
pub trait PageSource: Send + Sync {
    /// The next items from `from` on. How many make a page is the source's own data (its limit); nobody asks for a size.
    fn page(&self, from: Option<&PageCursor>) -> Page<ItemKey>;
}

/// What [`Paging`] keeps.
struct Loaded {
    next: Option<PageCursor>,
    load: Load,
    /// How many items came so far.
    count: usize,
    /// A page is being read.
    under_way: bool,
}

/// Pattern: State – how far a set is loaded, written once for every component. It only counts: the items of a page reach
/// the handle through the host's next `Listing` (A6.1, facts only through `renew`).
pub struct Paging {
    source: Arc<dyn PageSource>,
    loaded: Mutex<Loaded>,
}

impl Paging {
    /// Nothing loaded yet.
    pub fn new(source: Arc<dyn PageSource>) -> Self {
        Self {
            source,
            loaded: Mutex::new(Loaded {
                next: None,
                load: Load::Loading,
                count: 0,
                under_way: false,
            }),
        }
    }

    /// Where loading stands (loading, partial, done).
    pub fn load(&self) -> Load {
        lock(&self.loaded).load.clone()
    }

    /// How many in all.
    pub fn total(&self) -> Total {
        let loaded = lock(&self.loaded);
        match loaded.load {
            Load::Ready | Load::Empty => Total::Known(loaded.count),
            _ => Total::Unknown,
        }
    }

    /// Load the next page; `NotYet` while it is under way.
    pub fn load_more(&self) -> Told {
        let from = {
            let mut loaded = lock(&self.loaded);
            if loaded.under_way {
                return Told::NotYet(Pending::missing(Needed::of(NeedKey::fixed("page.loaded"))));
            }
            if matches!(loaded.load, Load::Ready | Load::Empty) {
                return done(false);
            }
            loaded.under_way = true;
            loaded.next.clone()
        };
        let page = self.source.page(from.as_ref());
        let mut loaded = lock(&self.loaded);
        loaded.under_way = false;
        loaded.count += page.items.len();
        loaded.load = match (&page.next, loaded.count) {
            (Some(_), count) => Load::Partial {
                missing: Vec::new(),
                total: count,
            },
            (None, 0) => Load::Empty,
            (None, _) => Load::Ready,
        };
        loaded.next = page.next;
        done(true)
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        let mut view = ViewState::EMPTY;
        if let Some(next) = &lock(&self.loaded).next {
            view.push("next-page", &next.0);
        }
        view
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let Some((_, cursor)) = view
            .entries()
            .into_iter()
            .find(|(key, _)| key == "next-page")
        else {
            return done(false);
        };
        let cursor = Some(PageCursor(cursor));
        let mut loaded = lock(&self.loaded);
        let changed = loaded.next != cursor;
        loaded.next = cursor;
        done(changed)
    }
}

/// Pattern: Mixin over a State object – paging.
pub trait Pages: Mounted {
    /// The ONE accessor a component writes.
    fn paging(&self) -> &Paging;

    /// Load the next page.
    fn load_more(&self) -> Told {
        self.paging().load_more()
    }
}
