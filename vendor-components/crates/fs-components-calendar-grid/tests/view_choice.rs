//! The grid and the view choice of the window: it follows, its switch tells, a view of another block is not its own.
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;
use std::sync::Arc;

use fs_components_calendar_grid::form_view::View;
use fs_components_calendar_grid::{CalendarGrid, Day, GridState, Mode, VecSource};
use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_core::view_choice::{ViewChoice, ViewName};
use fs_components_fields::{Look, Say};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use fs_types::CheckedName;

fn view(word: &str) -> ViewName {
    ViewName::parse(word).expect("a view word")
}

fn grid() -> CalendarGrid {
    let say: Arc<dyn Say> = Arc::new(str::to_owned);
    CalendarGrid::new(
        GridState::new(Mode::Month, Day::new(2026, 12, 8).expect("a day")),
        Arc::new(VecSource(Vec::new())),
        say,
        Look::of(fs_components_styles::style(StyleId::Admin), false),
    )
}

/// Kit row: the registry of the component and the key `views` of its block are the same list.
#[test]
fn the_views_of_the_registry_are_the_views_of_the_contract() {
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads");
    let block = catalog.block("calendar-grid").expect("the block");
    let contract: Vec<ViewName> = block.views.iter().cloned().map(ViewName::from).collect();
    assert_eq!(contract, Mode::view_names());
}

#[test]
fn the_grid_follows_the_window_and_its_switch_tells_the_window() {
    let window = Arc::new(ViewChoice::new(Mode::view_names(), view("week")));
    let grid = grid().following(Arc::clone(&window));
    assert_eq!(grid.snapshot().mode, Mode::Week);

    window.show(&view("agenda")).unwrap();
    assert_eq!(grid.snapshot().mode, Mode::Agenda);

    grid.set_mode(Mode::Day);
    assert_eq!(window.current(), view("day"));
    assert_eq!(grid.snapshot().mode, Mode::Day);
}

#[test]
fn a_view_of_another_block_leaves_the_grid_and_an_unoffered_mode_changes_nothing() {
    let window = Arc::new(ViewChoice::new(
        vec![view("month"), view("gantt")],
        view("month"),
    ));
    let grid = grid().following(Arc::clone(&window));
    window.show(&view("gantt")).unwrap();
    assert_eq!(grid.snapshot().mode, Mode::Month);
    grid.set_mode(Mode::Week);
    assert_eq!(grid.snapshot().mode, Mode::Month);
    assert_eq!(window.current(), view("gantt"));
}

#[test]
fn without_a_window_the_reader_still_switches() {
    let grid = grid();
    grid.set_mode(Mode::Week);
    assert_eq!(grid.snapshot().mode, Mode::Week);
}

fn input() -> FormInput {
    FormInput {
        form: "bars-in-time@1.0.0".to_owned(),
        rows: Vec::new(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// The place as the form view draws it: (month cells, all-day cells, the "day" button).
fn drawn(mounted: &dyn fs_components_core::form_view::BlincMounted) -> (usize, usize, bool) {
    let tree = ui::layout(mounted.build(900.0, 640.0), 900.0, 640.0);
    let n = |prefix: &str| {
        (0..42)
            .filter(|i| tree.query_by_id(&format!("{prefix}-{i}")).is_some())
            .count()
    };
    let day = tree.query_by_id("cal-mode-day").is_some();
    (n("cal-cell"), n("cal-allday"), day)
}

#[test]
fn the_form_view_follows_the_window_and_a_pinned_place_keeps_its_view() {
    let _g = ui::serial();
    let window = Arc::new(ViewChoice::new(
        vec![view("month"), view("week")],
        view("week"),
    ));
    let mount = |place: PlaceInfo| {
        let ctx = DrawCtx::new(
            place,
            (StyleId::Admin, false),
            Arc::new(str::to_owned),
            Locale::english(),
            Arc::new(NoWrite),
            Arc::new(input),
        )
        .with_view_choice(Arc::clone(&window));
        View.mount_on(&input(), ctx, Day::new(2026, 12, 8).expect("a day"))
    };
    let free = mount(PlaceInfo::default());
    let pinned = mount(PlaceInfo::default().with_view("month"));
    assert_eq!(drawn(&*free), (0, 7, false));
    assert_eq!(drawn(&*pinned), (42, 0, false));

    window.show(&view("month")).unwrap();
    assert_eq!(drawn(&*free), (42, 0, false));
    free.refresh(input());
    window.show(&view("week")).unwrap();
    assert_eq!(drawn(&*free), (0, 7, false));
    assert_eq!(drawn(&*pinned), (42, 0, false));
}
