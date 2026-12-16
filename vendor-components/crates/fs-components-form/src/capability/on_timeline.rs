//! Items in time.
//!
//! Pattern: Mixin over a State object – the shown range, zoom and today live in [`TimeWindow`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use fs_types::{BasicValue, Date, TimeSpan, TimeSpec};

use super::{Listing, Told, both, done, lock};
use crate::clock::Clock;
use crate::component::{ItemKey, Mounted, ViewState, word_name};
use crate::state::Reason;

word_name!(
    /// A zoom step by name (`day`, `week`, `month`): the steps are data.
    Zoom
);

/// What [`TimeWindow`] keeps.
struct Shown {
    span: TimeSpan,
    zoom: Option<Zoom>,
    /// The spans the last [`Listing`] brought; an item without one is undated (A6.2).
    spans: HashMap<ItemKey, TimeSpan>,
}

/// Pattern: Observer (Port) with Null Object – the shown span changed; the host reads the value for it again and tells a
/// new [`Listing`] (A6.2).
pub trait SpanWatch: Send + Sync {
    /// The window now shows `span`.
    fn shown(&self, span: &TimeSpan);
}

/// Pattern: Null Object – nobody watches the window.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWatch;

impl SpanWatch for NoWatch {
    fn shown(&self, _span: &TimeSpan) {}
}

/// Pattern: State – the window onto time, written once for every component; "today" comes from the clock, the zoom steps
/// are data.
pub struct TimeWindow {
    clock: Arc<dyn Clock>,
    steps: Vec<Zoom>,
    watch: Arc<dyn SpanWatch>,
    shown: Mutex<Shown>,
}

impl TimeWindow {
    /// A window with these zoom steps; `watch` is told once whenever the shown span changes.
    pub fn new(clock: Arc<dyn Clock>, steps: Vec<Zoom>, watch: Arc<dyn SpanWatch>) -> Self {
        Self {
            clock,
            steps,
            watch,
            shown: Mutex::new(Shown {
                span: TimeSpan::default(),
                zoom: None,
                spans: HashMap::new(),
            }),
        }
    }

    /// What is shown.
    pub fn shown(&self) -> TimeSpan {
        lock(&self.shown).span.clone()
    }

    /// Take the spans of `listing` (replaced whole); the shown span is NOT moved.
    pub fn renew(&self, listing: &Listing) -> Told {
        let mut shown = lock(&self.shown);
        let changed = &shown.spans != listing.spans();
        shown.spans.clone_from(listing.spans());
        done(changed)
    }

    /// Where `item` lies, as the last [`Listing`] said; `None` = undated (never on the axis).
    pub fn span_of(&self, item: &ItemKey) -> Option<TimeSpan> {
        lock(&self.shown).spans.get(item).cloned()
    }

    /// Show `span`.
    pub fn go(&self, span: &TimeSpan) -> Told {
        {
            let mut shown = lock(&self.shown);
            if &shown.span == span {
                return done(false);
            }
            shown.span = span.clone();
        }
        // told outside the lock: the watch may read the window
        self.watch.shown(span);
        done(true)
    }

    /// Show today.
    pub fn today(&self) -> Told {
        let epoch = Date::parse("1970-01-01").ok();
        let Some(today) = epoch.and_then(|day| day.plus_days(self.clock.today_days())) else {
            return Told::No(Reason::refused(409, "no-today"));
        };
        // a window of whole days keeps its width, from today on
        let shown = self.shown();
        let width = match (&shown.begin, &shown.end) {
            (Some(TimeSpec::On(begin)), Some(TimeSpec::On(end))) => begin.days_until(end),
            _ => 0,
        };
        let end = today.plus_days(width).unwrap_or(today);
        self.go(&TimeSpan {
            begin: Some(TimeSpec::On(today)),
            end: Some(TimeSpec::On(end)),
            due: None,
        })
    }

    /// Change the step.
    pub fn zoom(&self, to: &Zoom) -> Told {
        if !self.steps.contains(to) {
            return Told::No(Reason::refused(404, "no-zoom-step"));
        }
        let mut shown = lock(&self.shown);
        let changed = shown.zoom.as_ref() != Some(to);
        shown.zoom = Some(to.clone());
        done(changed)
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        let shown = lock(&self.shown);
        let mut view = ViewState::EMPTY;
        let parts = [
            ("begin", &shown.span.begin),
            ("end", &shown.span.end),
            ("due", &shown.span.due),
        ];
        for (key, at) in parts {
            if let Some(at) = at {
                view.push(key, &at.canonical());
            }
        }
        if let Some(zoom) = &shown.zoom {
            view.push("zoom", zoom.as_str());
        }
        view
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let mut span = TimeSpan::default();
        let mut zoom = None;
        for (key, text) in view.entries() {
            match key.as_str() {
                "begin" => span.begin = TimeSpec::parse(&text).ok(),
                "end" => span.end = TimeSpec::parse(&text).ok(),
                "due" => span.due = TimeSpec::parse(&text).ok(),
                "zoom" => zoom = Zoom::parse(&text).ok().filter(|to| self.steps.contains(to)),
                _ => {}
            }
        }
        let rezoomed = {
            let mut shown = lock(&self.shown);
            let rezoomed = shown.zoom != zoom;
            shown.zoom = zoom;
            rezoomed
        };
        both(done(rezoomed), self.go(&span))
    }
}

/// Pattern: Mixin over a State object – a timeline.
pub trait OnTimeline: Mounted {
    /// The ONE accessor a component writes.
    fn window(&self) -> &TimeWindow;

    /// Show `span`.
    fn go(&self, span: &TimeSpan) -> Told {
        self.window().go(span)
    }

    /// Show today.
    fn today(&self) -> Told {
        self.window().today()
    }

    /// Zoom to `to`.
    fn zoom(&self, to: &Zoom) -> Told {
        self.window().zoom(to)
    }
}
