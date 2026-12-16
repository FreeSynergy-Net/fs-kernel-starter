//! The month grid as a [`FormView`] of the form `bars-in-time`: the rows come through `read_bars` (the one adapter of the calendar
//! components) as items of the grid; a row that cannot be read is named and counted as a partial notice above the grid.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, a [`CalendarGrid`] over a [`VecSource`] out). The view of the
//! block is the one the place asks for (`ctx.place.view`: month, week, day or agenda; nothing asked = the month, the contract default);
//! In a window with a view choice, a place that names no view follows it and one that names a view stays on it (no switch);
//! a host without a choice gives the grid one of its own over all its views (the reader still switches).
//! the variant is the one the place asks for (`compact`: the small month of a side bar; nothing asked = the full grid).
//! A click on an item is `activate`, a right click on it `menu`, a click on a free day or time `quick-add` (see `write_events`); the keys only walk the cursor.

use std::sync::{Arc, Mutex, PoisonError};

pub use crate::calendar_core::partial_notice;
use crate::calendar_core::{BarEntry, BarsRead, Day, read_bars_said, today};
use blinc_layout::div::{Div, div};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;
use fs_components_core::keys::Key;
use fs_components_core::view_choice::ViewChoice;
use fs_components_fields::{Look, Say};

use crate::colour_notice::{faint_count, lines as colour_lines, notice as colour_notice};
use crate::place::{
    DEFAULT, agenda_days_of, agenda_empty_days_of, day_start_of, mode_of, variant_of,
    week_numbers_of, week_start_of,
};
use crate::write_events::WriteEvents;
use crate::{CalendarGrid, GridItem, GridState, Mode, Moment, VecSource};

/// The widget this view is (`widget` of the block `calendar-grid`).
pub const WIDGET: &str = "CalendarGrid";

/// The height the partial notice takes from the grid (one line and its padding).
const NOTICE_HEIGHT: f32 = 48.0;

/// What each further line of a notice adds.
const LINE_HEIGHT: f32 = 20.0;

unit_view! {
    /// The view of the block `calendar-grid`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let day = today(&ctx);
        self.mount_on(&input, ctx, day)
    }
}

impl View {
    /// [`FormView::mount`] with the day the month opens on (and marks as today); `mount` takes the clock (UTC: the context knows no
    /// clock and no zone yet, `DrawCtx` C2-V1).
    #[must_use]
    pub fn mount_on(&self, input: &FormInput, ctx: DrawCtx, today: Day) -> Box<dyn BlincMounted> {
        let read = read_bars_said(input, &*ctx.say);
        let mut state = GridState::new(mode_of(&ctx.place), today);
        state.today = Some(today);
        state.week_numbers = week_numbers_of(&ctx.place);
        state.agenda_days = agenda_days_of(&ctx.place);
        state.agenda_empty_days = agenda_empty_days_of(&ctx.place);
        state.variant = variant_of(&ctx.place);
        state.week_start = week_start_of(&ctx.place, &*ctx.dates);
        state.day_start = day_start_of(&ctx.place);
        state.now = Some(now_of(&ctx, today));
        let views = views_of(&ctx, state.mode);
        let grid = make(&read, &ctx, state, &views, None);
        Box::new(MountedCalendar(Mutex::new(Held {
            ctx,
            grid,
            views,
            invalid: read.invalid,
            unreadable: read.invalid_color.len(),
            entries: read.entries,
            total: input.rows.len(),
        })))
    }
}

/// The view choice of the grid: in a window with a choice what the context gives this place (the window's, or the fixed view of
/// the place), else its own over all views, starting at `start` (the mode of the place).
fn views_of(ctx: &DrawCtx, start: Mode) -> Arc<ViewChoice> {
    if ctx.has_view_choice() {
        ctx.view_choice(&DEFAULT.view_name())
    } else {
        Arc::new(ViewChoice::new(Mode::view_names(), start.view_name()))
    }
}

/// The item of the grid for an entry: an all-day entry ends the day before its exclusive end.
fn item_of(entry: &BarEntry) -> GridItem {
    let made = if entry.all_day {
        GridItem::all_day(
            &entry.key,
            &entry.label,
            entry.start.day,
            entry.end.day.add_days(-1),
        )
    } else {
        GridItem::timed(&entry.key, &entry.label, entry.start, entry.end)
    };
    match entry.color {
        Some(colour) => made.colour(colour),
        None => made,
    }
}

/// The grid over `read` in `state` (a refresh passes the state of the reader, so mode, month and choice stay).
fn make(
    read: &BarsRead,
    ctx: &DrawCtx,
    state: GridState,
    views: &Arc<ViewChoice>,
    old: Option<&CalendarGrid>,
) -> CalendarGrid {
    let items: Vec<GridItem> = read.entries.iter().map(item_of).collect();
    let say = Arc::clone(&ctx.say);
    let say: Arc<dyn Say> = Arc::new(move |key: &str| say(key));
    let grid = CalendarGrid::new(
        state,
        Arc::new(VecSource(items)),
        say,
        Look::of(ctx.style, ctx.look.1),
    )
    .localised(&ctx.locale, Arc::clone(&ctx.dates))
    .events(Arc::new(WriteEvents::new(ctx)));
    let grid = grid.following(Arc::clone(views));
    match old {
        Some(old) => grid.keep_scroll_of(old),
        None => grid,
    }
}

/// Now on the clock of the context (`today` is the day it opens on, the minute is the clock's: UTC, the context knows no zone yet).
fn now_of(ctx: &DrawCtx, today: Day) -> Moment {
    let minute = ctx.clock.now_unix().rem_euclid(86_400) / 60;
    Moment {
        day: today,
        minute: u16::try_from(minute).unwrap_or(0),
    }
}

/// The context, the grid and what could not be read.
struct Held {
    ctx: DrawCtx,
    grid: CalendarGrid,
    views: Arc<ViewChoice>,
    invalid: Vec<String>,
    unreadable: usize,
    entries: Vec<BarEntry>,
    total: usize,
}

struct MountedCalendar(Mutex<Held>);

impl MountedCalendar {
    fn held(&self) -> std::sync::MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl BlincMounted for MountedCalendar {
    fn build(&self, width: f32, height: f32) -> Div {
        let held = self.held();
        let mut root = div().w(width).h(height).flex_col();
        let mut grid_height = height;
        if !held.invalid.is_empty() {
            let notice =
                partial_notice(&held.ctx, &held.invalid, held.total).id("calendar-partial");
            root = root.child(notice.build());
            grid_height = (height - NOTICE_HEIGHT).max(0.0);
        }
        let palette = *Look::of(held.ctx.style, held.ctx.look.1).palette();
        let faint = faint_count(&held.entries, &palette);
        let lines = colour_lines(&held.ctx.locale, held.unreadable, faint);
        if let Some(colours) = colour_notice(&lines) {
            root = root.child(colours);
            grid_height =
                (grid_height - NOTICE_HEIGHT - LINE_HEIGHT * (lines.len() - 1) as f32).max(0.0);
        }
        root.child(held.grid.build(width, grid_height))
    }
}

impl Mounted for MountedCalendar {
    fn refresh(&self, input: FormInput) {
        let say = Arc::clone(&self.held().ctx.say);
        let read = read_bars_said(&input, &*say);
        let mut held = self.held();
        let grid = make(
            &read,
            &held.ctx,
            held.grid.snapshot(),
            &held.views,
            Some(&held.grid),
        );
        held.grid = grid;
        held.invalid = read.invalid;
        held.unreadable = read.invalid_color.len();
        held.entries = read.entries;
        held.total = input.rows.len();
    }

    fn key(&self, key: Key) -> bool {
        let grid = self.held().grid.clone();
        grid.key(key)
    }
}
