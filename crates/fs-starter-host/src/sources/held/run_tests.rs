//! The step key of two sessions with the SAME instance name (`tasks#1`): what two runs of the program one after the other are (the
//! first window of a program is always `#1`, every process counts its steps from 1). They must not make the same `(run, step)`: the
//! module takes an equal key as the repeat of ONE call and does the second write not (or refuses it with the wrong error).
//! Over `--sample-data` sessions (no window, no service process); the sample set is the board of `tests/data/board-sample.toml`.
//!
//! Pattern: none - tests of the Value Object `RunKey` as the session uses it.

use super::*;
use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits as LayoutLimits, OpenCatalog};
use fs_forms_run::Described;

use crate::registry::SystemPackaged;
use crate::sources::{Limits, Modules, StarterSources};

const BOARD: &str = include_str!("../../../tests/data/board-sample.toml");

/// One window of the program `tasks`, slot 1, as `fs-starter-host` opens the first window of a program.
fn first_window() -> Arc<HeldRecords> {
    let layout = read_layout(
        &mut BOARD.as_bytes(),
        std::path::Path::new("board.toml"),
        Format::Toml,
    )
    .expect("reads")
    .check(&OpenCatalog, &LayoutLimits::declared())
    .expect("checks");
    let sources = StarterSources::new(
        Modules::load(
            std::path::Path::new("/nonexistent/bundled"),
            std::path::Path::new("/nonexistent/system"),
            &SystemPackaged::new(),
        ),
        Limits::default(),
    )
    .named("tasks")
    .slot(Some(1));
    crate::sources::sample::connect(&sources, Described::of(Some(&layout)), &[]).expect("sample")
}

#[test]
fn two_runs_of_the_same_window_do_not_make_the_same_step_key() {
    let (a, b) = (first_window(), first_window());
    let (a, b) = (a.session().expect("level 2"), b.session().expect("level 2"));
    let (ka, kb) = (a.step(), b.step());
    assert!(
        ka.0.starts_with("tasks#1") && kb.0.starts_with("tasks#1"),
        "the same window name, as after a restart: {ka:?} {kb:?}"
    );
    assert_ne!(
        ka, kb,
        "the first write of both must not look like a repeat"
    );
}
