//! Carrying an appointment in the month and the week of the BLOCK `calendar-grid` (its form view over `bars-in-time` rows, not a bare
//! grid with a fake host): a described pointer input goes in, the call on the write port of the place comes out (slot `drop`, the record,
//! `start` and `end`). Not a real OS window: the claim is "replay, headless".
//!
//! Pattern: Fake (`Port`, a write port that records) behind the real view. Needs a graphics adapter and the feature `headless`.
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]

use std::sync::{Arc, Mutex, PoisonError};

use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_calendar_grid::Day;
use fs_components_calendar_grid::form_view::View;
use fs_components_core::clock::FixedClock;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::PlaceInfo;
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, WriteValue,
};
use fs_components_core::states::Load;
use fs_components_replay::{HeadlessDriver, parse, perform};
use fs_components_styles::StyleId;
use fs_components_words::Locale;

const W: f32 = 1000.0;
const H: f32 = 800.0;

/// 2026-12-08 09:00 UTC. The week view opens at the earliest of the working day, its first item and NOW: on the wall clock the axis
/// starts elsewhere around midnight and the carried item is not where the pointer goes.
const NOW: i64 = 1_796_720_400;

/// Blinc keeps theme and reactive state in process-wide singletons: one surface at a time.
static ONE: Mutex<()> = Mutex::new(());

/// The write port of one place: `bound` = the place has an `[[action]]` with the trigger `drop`.
struct Port {
    bound: bool,
    heard: Mutex<Vec<String>>,
}

impl FormWrite for Port {
    fn can(&self, _: &str, _: Option<&str>) -> bool {
        false
    }

    fn send(&self, _: &str, _: Option<&str>, _: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        panic!("a gesture never goes by a channel");
    }

    fn may_fire(&self, g: Gesture<'_>, _: Option<&str>) -> Result<(), WriteRefused> {
        if self.bound {
            Ok(())
        } else {
            Err(WriteRefused::unbound(g.trigger))
        }
    }

    fn fire(
        &self,
        g: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        let args: Vec<String> = args
            .iter()
            .map(|a| match &a.value {
                WriteValue::Time(t) => format!("{}={t}", a.name),
                other => format!("{}?{other:?}", a.name),
            })
            .collect();
        self.heard.lock().unwrap().push(format!(
            "{} {} {}",
            g.trigger,
            record.unwrap_or("-"),
            args.join(" ")
        ));
        Ok(WriteDone::default())
    }
}

fn input() -> FormInput {
    let row = |key: &str, start: &str, end: &str, all_day: &str| {
        FormRow::of(
            key,
            &[
                ("label", key),
                ("start", start),
                ("end", end),
                ("all-day", all_day),
            ],
        )
    };
    FormInput {
        form: "bars-in-time@1.1.0".to_owned(),
        rows: vec![
            row(
                "sync",
                "2026-12-08T10:15:00+01:00",
                "2026-12-08T11:45:00+01:00",
                "false",
            ),
            row("trip", "2026-12-16", "2026-12-17", "true"),
        ],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// The block as the window mounts it, in `view`, with a write port that binds `drop` or not.
fn block(view: &str, bound: bool) -> Option<(Arc<Port>, Headless)> {
    if !Headless::available() {
        eprintln!("no GPU adapter: skipped");
        return None;
    }
    let port = Arc::new(Port {
        bound,
        heard: Mutex::default(),
    });
    let mut place = PlaceInfo::default();
    place.view = Some(view.to_owned());
    let ctx = DrawCtx::new(
        place,
        (StyleId::Admin, false),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        port.clone(),
        Arc::new(input),
    )
    .with_clock(Arc::new(FixedClock::new(NOW)));
    let mounted = View.mount_on(&input(), ctx, Day::new(2026, 12, 8).unwrap());
    fs_components_widgets::live::set_min_gap_ms(0);
    let mut ui = Headless::new(W as u32, H as u32).ok()?;
    ui.theme(
        fs_components_render::host_theme_bundle(),
        ColorScheme::Light,
    );
    ui.mount(move |_| mounted.build(W, H));
    ui.settle();
    Some((port, ui))
}

/// Absolute bounds `(x, y, w, h)` of an element.
fn bounds(ui: &Headless, id: &str) -> (f32, f32, f32, f32) {
    let node = ui
        .find(&format!("#{id}"))
        .unwrap_or_else(|| panic!("no #{id}"));
    let b = ui.tree().get_absolute_bounds(node).expect("bounds");
    (b.x, b.y, b.width, b.height)
}

/// Press in the middle of `id`, glide by `(dx, dy)` and let go.
fn carry(ui: &mut Headless, id: &str, dx: f32, dy: f32) {
    let (x, y, w, h) = bounds(ui, id);
    let (x, y) = ((x + w / 2.0) as i64, (y + h / 2.0) as i64);
    let to = |x: i64, y: i64, ms: u32| {
        format!(r#"{{"type":"pointerMove","origin":"viewport","x":{x},"y":{y},"duration":{ms}}}"#)
    };
    let actions = format!(
        r#"{{"actions":[{{"type":"pointer","id":"s","parameters":{{"pointerType":"mouse"}},"actions":[{},{{"type":"pointerDown","button":0}},{},{},{{"type":"pointerUp","button":0}},{{"type":"pause","duration":50}}]}}]}}"#,
        to(x, y, 0),
        to(x, y + 12, 100),
        to(x + dx as i64, y + dy as i64, 200),
    );
    let mut driver = HeadlessDriver::new(ui);
    perform(&parse(&actions).expect("valid"), &mut driver).expect("played");
}

fn heard(port: &Port) -> Vec<String> {
    port.heard.lock().unwrap().clone()
}

#[test]
fn in_the_month_a_carried_appointment_keeps_its_time_of_day_and_length() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some((port, mut ui)) = block("month", true) else {
        return;
    };
    let (_, _, cell, _) = bounds(&ui, "cal-cell-0");
    carry(&mut ui, "cal-item-sync", cell, 0.0);
    assert_eq!(
        heard(&port),
        ["drop sync start=2026-12-09T10:15:00 end=2026-12-09T11:45:00"]
    );
}

#[test]
fn in_the_month_an_all_day_appointment_stays_whole_days() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some((port, mut ui)) = block("month", true) else {
        return;
    };
    let (_, _, cell, _) = bounds(&ui, "cal-cell-0");
    carry(&mut ui, "cal-item-trip", cell, 0.0);
    // two days long as before, the end is the LAST day; no `all-day` argument: the record keeps what it is
    assert_eq!(
        heard(&port),
        ["drop trip start=2026-12-17T00:00:00 end=2026-12-18T00:00:00"]
    );
}

#[test]
fn in_the_week_a_carried_appointment_moves_by_day_and_time() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some((port, mut ui)) = block("week", true) else {
        return;
    };
    let (_, _, col, day) = bounds(&ui, "cal-col-1");
    carry(&mut ui, "cal-item-sync", col, day / 24.0 * 1.5);
    assert_eq!(
        heard(&port),
        ["drop sync start=2026-12-09T11:45:00 end=2026-12-09T13:15:00"]
    );
}

#[test]
fn a_place_without_a_drop_action_sends_nothing() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    for view in ["month", "week"] {
        let Some((port, mut ui)) = block(view, false) else {
            return;
        };
        let (_, _, width, _) = bounds(
            &ui,
            if view == "month" {
                "cal-cell-0"
            } else {
                "cal-col-1"
            },
        );
        carry(&mut ui, "cal-item-sync", width, 0.0);
        assert!(heard(&port).is_empty(), "{view}: {:?}", heard(&port));
    }
}
