//! The calendar names the host package brings: `<SHARE_DIR>/dates/<tag>/names.blob` for the languages of `packaging/dates.toml` (CLDR through ICU4X, packed by
//! `packaging/prepare.sh`). Pattern: Contract test – the package layout and the reader `DateDir` (fs-components-mf2) must name the same place. The host reads
//! them through the port `Sources::dates` (K-W3, wave 23; `tests/dates_host.rs`). Tests: example-based. Mutants: the dest of an asset one folder up or down; a language missing
//! from `dates.toml` or from the packed folder; the `dates` folder renamed; `DateDir::new` pointed at the wrong root (neutral names, "Mon").
//! Test 3 is `ignore`d without packed names; it checks packer and reader, not the layout (test 1 does).

#![cfg(unix)]

mod support;
use support::install::no_system;

use std::fs;
use std::path::{Path, PathBuf};

use fs_components_mf2::{DateDir, date_names};
use fs_components_words::{Locale, Weekday, Width};
use fs_starter::SHARE_DIR;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn locales() -> Vec<String> {
    let text = fs::read_to_string(root().join("packaging/dates.toml")).expect("read dates.toml");
    let table: toml::Table = text.parse().expect("parse dates.toml");
    table["locales"]
        .as_array()
        .expect("locales is a list")
        .iter()
        .map(|v| v.as_str().expect("a tag").to_owned())
        .collect()
}

fn assets(format: &str) -> Vec<(String, String)> {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("read Cargo.toml");
    let m: toml::Table = text.parse().expect("parse Cargo.toml");
    let meta = &m["package"]["metadata"][format]["assets"];
    meta.as_array()
        .expect("assets")
        .iter()
        .map(|a| match a {
            toml::Value::Table(t) => (
                t["source"].as_str().unwrap().to_owned(),
                t["dest"].as_str().unwrap().to_owned(),
            ),
            toml::Value::Array(v) => (
                v[0].as_str().unwrap().to_owned(),
                v[1].as_str().unwrap().to_owned(),
            ),
            other => panic!("asset {other}"),
        })
        .filter(|(s, _)| s.ends_with("/*/names.blob"))
        .collect()
}

#[test]
fn the_packages_put_the_names_where_date_dir_reads_them() {
    let dates = format!("{SHARE_DIR}/dates/");
    let rpm = assets("generate-rpm");
    assert_eq!(
        rpm,
        [("packaging/dates/*/names.blob".to_owned(), dates.clone())],
        "rpm asset"
    );
    let deb = assets("deb");
    assert_eq!(
        deb,
        [(
            "../../packaging/dates/*/names.blob".to_owned(),
            dates.trim_start_matches('/').to_owned()
        )],
        "deb asset"
    );
}

#[test]
fn the_languages_are_a_list_in_toml_and_each_has_a_text_source() {
    let tags = locales();
    assert!(
        tags.contains(&"de".to_owned()) && tags.contains(&"en".to_owned()),
        "{tags:?}"
    );
    for tag in &tags {
        assert!(
            root()
                .join("crates/fs-starter/texts")
                .join(format!("{tag}.mf2"))
                .is_file(),
            "no text source of {tag}"
        );
    }
}

/// The folder the package manager would make: `<root>/dates/<tag>/names.blob`, from what `prepare.sh` packed.
fn installed(into: &Path) {
    let packed = root().join("packaging/dates");
    for tag in locales() {
        let to = into.join("dates").join(&tag);
        fs::create_dir_all(&to).unwrap();
        fs::copy(packed.join(&tag).join("names.blob"), to.join("names.blob"))
            .unwrap_or_else(|e| panic!("run packaging/prepare.sh first (names of {tag}): {e}"));
    }
}

/// Needs the packed names (`packaging/prepare.sh`), so it is `ignore`d in the check CI; only the local gate runs it, with
/// `-- --include-ignored` (the package build and package-probe run no tests). It does NOT check the layout itself (`installed()` builds it): the layout contract is test 1; this one checks packer <-> reader.
#[test]
#[ignore = "needs packaging/prepare.sh (packaging/dates)"]
fn german_and_english_names_load_from_the_installed_layout() {
    let dir = tempfile::tempdir().unwrap();
    installed(dir.path());
    let dates = DateDir::new(dir.path());
    let de = date_names(&dates, &Locale::parse("de").unwrap());
    assert_eq!(de.weekday(Weekday::Monday, Width::Long), "Montag");
    assert_eq!(de.month(11, Width::Long), "November");
    assert_eq!(de.month_title(2026, 11, Width::Long), "November 2026");
    let en = date_names(&dates, &Locale::parse("en").unwrap());
    assert_eq!(en.weekday(Weekday::Monday, Width::Long), "Monday");
    assert_eq!(en.month_title(2026, 11, Width::Long), "November 2026");
    // A language without a package stays neutral, and so does the wrong root (the counter-probe of the layout).
    let fr = date_names(&dates, &Locale::parse("fr").unwrap());
    assert_eq!(fr.weekday(Weekday::Monday, Width::Short), "Mon");
    let wrong = date_names(
        &DateDir::new(dir.path().join("dates")),
        &Locale::parse("de").unwrap(),
    );
    assert_eq!(wrong.weekday(Weekday::Monday, Width::Long), "Mon");
}

/// The names the WINDOW gets through the port of the host (`Sources::dates`, rooted at the installed layout): German and English
/// names, and no line when the packages are there. Needs the packed names like the test above; this one is the connection of the host.
#[test]
#[ignore = "needs packaging/prepare.sh (packaging/dates)"]
fn the_host_port_gives_the_window_german_and_english_names() {
    use fs_forms_run::Sources;
    let dir = tempfile::tempdir().unwrap();
    installed(dir.path());
    let sources = fs_starter_host::sources::StarterSources::in_places(&no_system())
        .with_dates_root(dir.path());
    let dates = Sources::dates(&sources);
    let de = date_names(&*dates, &Locale::parse("de").unwrap());
    assert_eq!(de.weekday(Weekday::Monday, Width::Long), "Montag");
    assert_eq!(de.month_title(2026, 11, Width::Long), "November 2026");
    let en = date_names(&*dates, &Locale::parse("en").unwrap());
    assert_eq!(en.weekday(Weekday::Monday, Width::Long), "Monday");
    let said = std::cell::Cell::new(0);
    let _ = sources.dates_for(&Locale::parse("de").unwrap(), |_| said.set(said.get() + 1));
    assert_eq!(said.get(), 0, "the packages are there: no line");
}
