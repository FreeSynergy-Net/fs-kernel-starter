//! `--sample-data` follows a choice as the real road does: a source in a template scope (`{selected-list}`, `members?group={selected-list}`)
//! reads NOTHING while nothing is chosen (its scope `""` would be "all": the detail would be refused as one record without an id, the
//! members pane would list every person); after a choice (`Records::rescope`) it is read in the scope the choice makes of it, so the detail
//! shows the chosen record. Sources without a template are read at the start, as before.
//!
//! Pattern: none - tests through the port `open` of `fs-forms-run`, as the window calls it, then the gesture `rescope`.
#![cfg(unix)]

use std::path::Path;
use std::sync::Arc;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits, OpenCatalog};
use fs_forms_run::{Config, Described, Records, open, session_locale, view_of, words};
use fs_starter_host::registry::SystemPackaged;
use fs_starter_host::sources::{Limits as Borders, Modules, StarterSources};

const FOLLOW: &str = include_str!("data/people-follow-sample.toml");
/// The name the choice in the list goes into (the switch `scope` of the place; the default of a list without one).
const CHOOSER: &str = "all";

/// The records of the window of the description `text`, from the sample alone (no module is known, the folders do not exist).
fn window(text: &str) -> Arc<dyn Records> {
    let layout = read_layout(&mut text.as_bytes(), Path::new("follow.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks");
    let sources = StarterSources::new(
        Modules::load(
            Path::new("/nonexistent/bundled"),
            Path::new("/nonexistent/system"),
            &SystemPackaged::new(),
        ),
        Borders::default(),
    );
    let c = Config {
        sample_data: true,
        ..Config::default()
    };
    let o = open(
        &c,
        &view_of(&layout, "en"),
        &Described::of(Some(&layout)),
        &words(&session_locale()),
        Path::new("x"),
        &sources,
    );
    assert!(o.notice.is_none(), "{:?}", o.notice);
    o.records
}

/// The rows of source `n` (all its forms).
fn rows(r: &Arc<dyn Records>, n: u32) -> Vec<(String, String)> {
    r.forms()
        .iter()
        .filter(|f| f.source == n)
        .flat_map(|f| f.rows.iter())
        .map(|row| (row.key.clone(), format!("{row:?}")))
        .collect()
}

#[test]
fn a_template_source_is_not_read_at_the_start_and_no_notice_is_made_of_it() {
    let r = window(FOLLOW);
    assert!(!rows(&r, 1).is_empty(), "the list is read at the start");
    assert!(rows(&r, 2).is_empty(), "the detail reads nothing yet");
    assert!(rows(&r, 3).is_empty(), "the members read nothing yet");
    assert!(
        r.source_problems().is_empty(),
        "an honest empty state, no notice: {:?}",
        r.source_problems()
    );
    assert_eq!(r.stale(), None);
}

#[test]
fn a_choice_reads_the_detail_with_the_chosen_id_and_every_source_that_follows_it() {
    let r = window(FOLLOW);
    let (key, _) = rows(&r, 1).remove(0);
    assert!(r.rescope(CHOOSER, Some(&key)), "read again");
    let detail = rows(&r, 2);
    assert_eq!(detail.len(), 1, "ONE record: {detail:?}");
    assert_eq!(detail[0].0, key, "the chosen one");
    assert!(!rows(&r, 3).is_empty(), "the second source follows too");
    assert!(r.source_problems().is_empty(), "{:?}", r.source_problems());
    // the choice taken back: they rest again (a template with nothing chosen reads nothing)
    assert!(r.rescope(CHOOSER, None), "read again");
    assert!(rows(&r, 2).is_empty() && rows(&r, 3).is_empty(), "rest");
    assert!(!rows(&r, 1).is_empty(), "the list is untouched");
}

#[test]
fn the_choice_of_another_record_moves_the_detail() {
    let r = window(FOLLOW);
    let list = rows(&r, 1);
    assert!(list.len() >= 2, "the sample has several people");
    for (key, _) in list.iter().take(2) {
        assert!(r.rescope(CHOOSER, Some(key)));
        assert_eq!(&rows(&r, 2)[0].0, key);
    }
}

#[test]
fn a_choice_no_source_follows_changes_nothing() {
    let r = window(FOLLOW);
    assert!(!r.rescope("elsewhere", Some("x")), "nothing follows it");
    assert_eq!(rows(&r, 2).len(), 0);
}
