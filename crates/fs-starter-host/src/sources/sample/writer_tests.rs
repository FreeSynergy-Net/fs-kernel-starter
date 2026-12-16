//! A call goes to the sample source it names: two sources serve a form of the same name (made from the same description), and a move on
//! source 2 changes source 2 alone. A call that names none then goes nowhere.
//!
//! Pattern: none - tests of the Adapter `SampleWriter`.

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits as LayoutLimits, OpenCatalog};
use fs_forms_run::{CatalogBlockForms, Described, Invocation, SourceId, Writer};
use fs_forms_testdata::SampleSpec;

use super::*;
use crate::sources::answer::Limits;
use crate::sources::connect::identity;
use crate::sources::follow::Wires;

const BOARD: &str = include_str!("../../../tests/data/board-sample.toml");
const FORM: &str = "cards-in-columns";

/// The sample board twice, as source 1 and source 2.
fn two_sources() -> SampleWriter {
    let layout = read_layout(
        &mut BOARD.as_bytes(),
        std::path::Path::new("board.toml"),
        Format::Toml,
    )
    .expect("reads")
    .check(&OpenCatalog, &LayoutLimits::declared())
    .expect("checks");
    let described = Described::of(Some(&layout));
    let specs = SampleSpec::from_description(&layout, &CatalogBlockForms, described.sample())
        .expect("a spec");
    let me = identity(Some("tasks"), Some(1));
    let units = [1, 2]
        .into_iter()
        .map(|source| {
            let mut set = specs[0].build().expect("builds");
            crate::sources::sample::bind::commands(&mut set);
            let own = crate::sources::sample::unit::wires_of(&set.declared, source, &[]);
            let wires = Wires::new(own.clone(), std::collections::BTreeSet::new());
            Arc::new(Unit::start(set, source, &own, wires, &me, Limits::default()).expect("starts"))
        })
        .collect();
    SampleWriter::new(units)
}

/// The column of every card, per source.
fn columns(w: &SampleWriter, source: u32) -> Vec<(String, String)> {
    w.reload()
        .expect("reads")
        .iter()
        .filter(|d| d.source == source)
        .flat_map(|d| &d.rows)
        .map(|r| (r.key.clone(), r.get("column").unwrap_or("").to_owned()))
        .collect()
}

fn move_call(source: SourceId, record: &str) -> Invocation {
    Invocation {
        source,
        form: FORM.to_owned(),
        command: "task.move".to_owned(),
        record: Some(record.to_owned()),
        args: vec![("column".to_owned(), "a-new-column".to_owned())],
        expect: None,
    }
}

#[test]
fn a_call_goes_to_the_source_it_names() {
    let w = two_sources();
    let (one, two) = (columns(&w, 1), columns(&w, 2));
    let key = two[0].0.clone();
    w.invoke(&move_call(SourceId::from_layout(2), &key))
        .expect("accepted");
    assert_eq!(columns(&w, 1), one, "source 1 is untouched");
    assert_ne!(columns(&w, 2), two, "source 2 moved");
}

#[test]
fn a_call_that_names_no_source_of_two_goes_nowhere() {
    let w = two_sources();
    let (one, two) = (columns(&w, 1), columns(&w, 2));
    let refused = w
        .invoke(&move_call(SourceId::UNSAID, &one[0].0))
        .expect_err("no choice, no call");
    assert_eq!(refused.code, "host-notice-sample-form-unknown");
    assert_eq!((columns(&w, 1), columns(&w, 2)), (one, two));
}
