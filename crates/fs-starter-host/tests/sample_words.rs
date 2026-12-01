//! `--sample-data` says the words of the installed module (card K1 "sample path"): a window with test data and the module `person`
//! installed gets the description of the data types (`catalog/types.bin`) and the words (`catalog/texts/`) from the SAME step as a real
//! read (`StarterSources::describe`: `types::attach`, `PackedWords::of`), so a head of the list is "Email addresses" and not the field
//! name `emails`. The files are the bytes of the real module (`tests/data/person`, the copy `type_catalog.rs` reads), the oracle is the
//! reader of the real road applied to the same folder. Without the module the heads stay the field names (said honestly, no second
//! source of the words in the host).
//!
//! Pattern: Characterization test - the sample road against the real road on the same package files (no copy of any word in the test).
#![cfg(unix)]

use std::path::{Path, PathBuf};

use fs_components_words::{Args, Locale, TextId};
use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_forms_run::{Config, Described, Opened, input_of, open, session_locale, view_of, words};
use fs_starter_host::registry::SystemPackaged;
use fs_starter_host::sources::words::PackedWords;
use fs_starter_host::sources::{Limits as Borders, Modules, StarterSources, types};

mod support;
use support::install::{GOOD_FORMS, commands};

/// Copy of fs-forms `forms/people/P-F2-einzel.toml` (a window on the type `Profile` of the module `person`).
const PEOPLE: &str = include_str!("data/people-single-sample.toml");

fn package() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/person")
}

fn layout() -> Layout {
    read_layout(&mut PEOPLE.as_bytes(), Path::new("p.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks")
}

/// A bundled folder with the module `person` and, if asked, the files of its package (`types.bin`, `texts/`) copied byte for byte.
fn bundled(with_package: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let catalog = dir.path().join("person/catalog");
    std::fs::create_dir_all(&catalog).unwrap();
    std::fs::write(catalog.join("commands.json"), commands("person", "0.0.1")).unwrap();
    std::fs::write(catalog.join("forms.json"), GOOD_FORMS).unwrap();
    if with_package {
        let from = package().join("catalog");
        std::fs::copy(from.join("types.bin"), catalog.join("types.bin")).unwrap();
        std::fs::create_dir(catalog.join("texts")).unwrap();
        for f in std::fs::read_dir(from.join("texts")).unwrap().flatten() {
            std::fs::copy(f.path(), catalog.join("texts").join(f.file_name())).unwrap();
        }
    }
    dir
}

fn opened(bundled: &Path) -> Opened {
    let layout = layout();
    let sources = StarterSources::new(
        Modules::load(
            bundled,
            Path::new("/nonexistent/system"),
            &SystemPackaged::new(),
        ),
        Borders::default(),
    );
    let c = Config {
        sample_data: true,
        ..Config::default()
    };
    open(
        &c,
        &view_of(&layout, "en"),
        &Described::of(Some(&layout)),
        &words(&session_locale()),
        Path::new("x"),
        &sources,
    )
}

#[test]
fn the_sample_road_gives_the_description_and_the_words_of_the_installed_module() {
    let dir = bundled(true);
    let o = opened(dir.path());
    assert!(o.notice.is_none(), "{:?}", o.notice);
    let forms = o.records.forms();
    assert!(!forms.is_empty(), "the sample made forms");
    // the oracle: the readers of the real road on the same folder
    let registry = types::read(&dir.path().join("person"))
        .unwrap()
        .expect("a catalog");
    for data in forms.iter() {
        let want = registry.get(&data.data_type);
        assert_eq!(
            format!("{:?}", data.type_description.as_ref()),
            format!("{want:?}"),
            "form {} of type {}",
            data.declared.form.name,
            data.data_type
        );
    }
    let heads: Vec<String> = forms
        .iter()
        .flat_map(|d| input_of(d).channels.into_iter().flat_map(|c| c.fields))
        .map(|f| f.label)
        .collect();
    assert!(
        heads.iter().any(|l| l == "person.emails"),
        "the heads are word ids of the module: {heads:?}"
    );
    // the words: the same sentences as `PackedWords::of` gives for the same folder
    let mine = o.records.module_words().expect("the module brings words");
    let real = PackedWords::of(&dir.path().join("person"), "person").expect("words");
    for (tag, sentence) in [("en", "Email addresses"), ("de", "E-Mail-Adressen")] {
        let locale = Locale::parse(tag).unwrap();
        let say = |w: &dyn fs_forms_run::ModuleWords| {
            w.in_locale(&locale)
                .say(&TextId::new("person.emails"), &Args::new())
                .text()
                .to_owned()
        };
        assert_eq!(say(&*mine), say(&*real));
        assert_eq!(say(&*mine), sentence);
    }
}

#[test]
fn a_module_that_is_not_installed_leaves_the_field_names() {
    let o = opened(Path::new("/nonexistent/bundled"));
    assert!(o.notice.is_none(), "{:?}", o.notice);
    assert!(o.records.module_words().is_none());
    for data in o.records.forms().iter() {
        assert!(data.type_description.is_none());
    }
}
