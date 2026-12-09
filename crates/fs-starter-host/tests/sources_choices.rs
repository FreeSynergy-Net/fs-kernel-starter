//! The options of a command parameter with a `source` are a page the window reads from its module (`Records::page` over the port
//! `Writer`): without it a settings row cannot be changed (the question is refused and nothing reaches the module).
//!
//! Pattern: Contract test - `Records::page` of a connected window against the fake module as a service process.

mod support;
use std::path::Path;

use fs_forms_run::{FormAt, SourceId, Sources, Want};
use fs_starter_host::sources::{DeclaredModules, ModuleName};
use support::requires::{all, module};

#[test]
fn a_window_reads_the_page_of_a_parameter_source_from_its_module() {
    let installed = all(&[module("ch1", "0.1.0", "[]")], 5000);
    let declared: DeclaredModules = [ModuleName::of_range("ch1")].into_iter().collect();
    let want = Want {
        n: 1,
        range: "ch1@>=0.1.0, <0.2.0".into(),
        data_type: "Card".into(),
        scope: String::new(),
        forms: Vec::new(),
        follows: None,
        template: None,
    };
    let window = installed
        .sources
        .clone()
        .declaring(declared)
        .connect_wanted(&[want], None, Path::new("x"))
        .expect("connected");
    let at = |form| FormAt::new(SourceId::from_layout(1), form);

    let rows = window
        .page(at("cards-in-columns@1.0.0"), "")
        .expect("the module is asked")
        .expect("read");
    assert!(!rows.is_empty());
    assert!(rows[0].get("label").is_some(), "{rows:?}");

    // the scope goes to the module as it is: the fake has none and says so itself
    let scope = window.page(at("cards-in-columns@1.0.0"), "x").unwrap_err();
    assert_eq!(scope.code, "form-source-unknown-scope");
    // a form the module does not declare, or in a version it does not have, is not asked
    for form in [
        "rows@1.0.0",
        "cards-in-columns@2.0.0",
        "cards-in-columns@1.9.0",
    ] {
        let no = window.page(at(form), "").unwrap_err();
        assert_eq!(no.code, "form-source-unknown-form", "{form}");
    }
}
