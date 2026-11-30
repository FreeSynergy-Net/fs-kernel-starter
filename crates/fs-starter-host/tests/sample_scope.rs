//! `--sample-data` with a source that has a scope (people-detail, P-F2, `single-record` of ONE person): the scope of the `Want` goes to
//! the sample module as it stands and only the forms the blocks draw (`Want::forms`) are read. Before, the scope was always empty and
//! the module (as a real one) refused `single-record` without an id (`form-source-unknown-scope`, 404), so no person was shown.
//!
//! Pattern: none - one test through the port `open` of `fs-forms-run`, as the window calls it.
#![cfg(unix)]

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits, OpenCatalog};
use fs_forms_run::{Config, Described, open, session_locale, view_of, words};
use fs_starter_host::registry::SystemPackaged;
use fs_starter_host::sources::{Limits as Borders, Modules, StarterSources};

/// Copy of fs-forms `forms/people/P-F2-einzel.toml` (the description of the single person).
const PEOPLE_SINGLE: &str = include_str!("data/people-single-sample.toml");

#[test]
fn one_record_of_a_scoped_source_is_read_with_its_scope() {
    let layout = read_layout(
        &mut PEOPLE_SINGLE.as_bytes(),
        Path::new("people-single.toml"),
        Format::Toml,
    )
    .expect("reads")
    .check(&OpenCatalog, &Limits::declared())
    .expect("checks");
    // no module is known and the folders do not exist: whatever is shown came from the sample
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
    let forms = o.records.forms();
    let names: Vec<&str> = forms
        .iter()
        .map(|f| f.declared.form.name.as_str())
        .collect();
    assert_eq!(
        names,
        ["single-record"],
        "only the form the block draws is read"
    );
    assert!(
        o.records.source_problems().is_empty(),
        "no problem line: {:?}",
        o.records.source_problems()
    );
    let said = format!("{:?}", forms[0].rows);
    assert!(
        said.contains("Amara Zolenko"),
        "the person is in the page: {said}"
    );
}
