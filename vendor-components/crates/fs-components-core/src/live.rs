//! A widget that draws again when its state changes.
//!
//! Pattern: Observer — a counter signal per widget instance; the view depends on it and a change
//! of the state bumps it. Hides how Blinc keeps state across rebuilds. Plus Proxy: Blinc keeps the
//! redraw closure for the whole process, so it only gets a weak proxy of the view; the element on
//! screen owns the view, and what a view holds goes when its element goes.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use blinc_core::BlincContextState;
use blinc_core::events::EventType;
use blinc_core::reactive::Signal;
use blinc_layout::div::Div;
use blinc_layout::prelude::NoState;
use blinc_layout::stateful::stateful_with_key;

static NEXT: AtomicU64 = AtomicU64::new(1);
static TICK: AtomicU64 = AtomicU64::new(1);
/// The least time between two draws of one widget caused by `refresh` (milliseconds); change it
/// with [`set_min_gap_ms`].
pub const MIN_GAP_MS: u64 = 60;
static GAP: AtomicU64 = AtomicU64::new(u64::MAX);

/// Cap the gap between two draws caused by `refresh` for every widget (0: every refresh draws, as
/// tests want).
pub fn set_min_gap_ms(ms: u64) {
    GAP.store(ms, Ordering::Relaxed);
}
/// Per widget: the time of its last draw and whether a trailing draw waits.
static THROTTLE: Mutex<BTreeMap<u64, (u64, bool)>> = Mutex::new(BTreeMap::new());

fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    u64::try_from(
        START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_millis(),
    )
    .unwrap_or(u64::MAX)
}

/// What one live area draws: the view of the latest build. Only elements own it strongly.
struct Area(Mutex<Arc<dyn Fn() -> Div + Send + Sync>>);

/// The areas on screen by their key, so that every build of one area shares one [`Area`]: Blinc may
/// keep the nodes (and handlers) of an earlier build, which then still own what is drawn now.
static AREAS: Mutex<BTreeMap<String, Weak<Area>>> = Mutex::new(BTreeMap::new());

/// An event nobody sends: a handler under it only carries the [`Area`] on its node, and Blinc drops
/// it with the node.
const HOLD: EventType = EventType::MAX;

impl Area {
    /// The area of `key` that is still held, now drawing `view`, or a new one.
    fn of(key: &str, view: Arc<dyn Fn() -> Div + Send + Sync>) -> Arc<Self> {
        let mut areas = AREAS.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(area) = areas.get(key).and_then(Weak::upgrade) else {
            areas.retain(|_, area| area.strong_count() > 0);
            let area = Arc::new(Self(Mutex::new(view)));
            areas.insert(key.to_owned(), Arc::downgrade(&area));
            return area;
        };
        drop(areas);
        // the replaced view is dropped after the lock is free: dropping it may drop whole widgets
        let old = std::mem::replace(
            &mut *area.0.lock().unwrap_or_else(PoisonError::into_inner),
            view,
        );
        drop(old);
        area
    }

    fn draw(&self) -> Div {
        let view = Arc::clone(&self.0.lock().unwrap_or_else(PoisonError::into_inner));
        view()
    }
}

/// The redraw handle of one widget instance (also for workbenches that join several widgets). Cheap to copy.
#[derive(Clone, Copy, Debug)]
pub struct Live {
    id: u64,
    gap: u64,
}

impl Live {
    /// The least time between two draws of this widget caused by `refresh`. A widget whose draw is
    /// costly sets a long one: a draw that takes longer than the gap between two feeds would keep the
    /// interface thread busy for good (found with a feed every 40 ms: the window froze).
    #[must_use]
    pub fn gap(mut self, ms: u64) -> Self {
        self.gap = ms;
        self
    }

    /// A new instance with its own counter.
    pub fn new() -> Self {
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            gap: 0,
        }
    }

    /// A signal, not a `State`: `State::update` does not reach a live area when the notifier of the
    /// window was not installed (found by test), a signal always does.
    fn counter(self) -> Signal<u64> {
        BlincContextState::get().use_signal_keyed(&format!("fs-live-{}", self.id), || 0u64)
    }

    /// Ask the view to draw again soon: at most one draw per [`MIN_GAP_MS`] however fast the host
    /// feeds (a draw that costs more than the gap between two feeds would starve every frame), the
    /// last change always gets its draw. Nothing happens when no window or picture exists yet.
    pub fn refresh(self) {
        if !BlincContextState::is_initialized() {
            return;
        }
        let now = now_ms();
        let spawn = {
            let mut map = THROTTLE.lock().unwrap_or_else(PoisonError::into_inner);
            let slot = map.entry(self.id).or_default();
            if now.saturating_sub(slot.0) >= self.gap.min(GAP.load(Ordering::Relaxed)) {
                None
            } else if slot.1 {
                Some(false) // a trailing draw is already waiting
            } else {
                slot.1 = true;
                Some(true)
            }
        };
        match spawn {
            None => self.refresh_now(),
            Some(true) => {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(
                        self.gap.min(GAP.load(Ordering::Relaxed)),
                    ));
                    self.refresh_now();
                });
            }
            Some(false) => {}
        }
    }

    /// Draw again at once (a question appearing must not wait).
    pub fn refresh_now(self) {
        if BlincContextState::is_initialized() {
            {
                let mut map = THROTTLE.lock().unwrap_or_else(PoisonError::into_inner);
                *map.entry(self.id).or_default() = (now_ms(), false);
            }
            // a fresh number every time: two refreshes before one frame must not write the same value
            self.counter().set(TICK.fetch_add(1, Ordering::Relaxed));
        }
    }

    /// A container that builds `view` again after every [`Live::refresh`]. `slot` names the area:
    /// two areas of one widget must have two names (one name makes them one area).
    pub fn region<E, F>(self, slot: &str, view: F) -> impl crate::Element + use<E, F>
    where
        E: crate::Element + 'static,
        F: Fn() -> E + Send + Sync + 'static,
    {
        self.view(slot, move || {
            blinc_layout::div::div().w_full().child(view())
        })
    }

    /// Draws `view` into the live region `slot`; the building block of [`Self::region`].
    ///
    /// `view` may hold anything, strongly too: the returned element (and its nodes in the window)
    /// owns it. Keep the element in the tree: one that is thrown away takes its view with it.
    pub fn view(self, slot: &str, view: impl Fn() -> Div + Send + Sync + 'static) -> Div {
        let key = format!("fs-live-view-{}-{slot}", self.id);
        let area = Area::of(&key, Arc::new(view));
        let proxy = Arc::downgrade(&area);
        let live = stateful_with_key::<NoState>(key)
            .deps([self.counter().id()])
            .on_state(move |_| {
                // gone: no element of this area is left, nothing is on screen to fill
                proxy
                    .upgrade()
                    .map_or_else(blinc_layout::div::div, |area| area.draw())
            });
        blinc_layout::div::div()
            .w_full()
            .on_event(HOLD, move |_| {
                std::hint::black_box(&area);
            })
            .child(live)
    }
}

impl Default for Live {
    fn default() -> Self {
        Self::new()
    }
}
