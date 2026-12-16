//! SN-2: the declared kind is a value kind of fs-types; the old `Kind` is a facade; `by-nature` sets the floor.
//!
//! Pattern: Value object (`DeclaredKind`) read through its trait (`ValueKind`).
mod support;

use fs_settings::{CatalogFile, DeclaredKind, Declares, Kind, ProgramRule, ShellSettings, Value};
use fs_types::value_kind::{ValueKind, Written};
use fs_types::{CheckedName, TypeProblem};
use support::{name, text};

fn checked(kind: Kind, typed: &str) -> Result<String, TypeProblem> {
    DeclaredKind::from(kind)
        .check(&Written::new(typed))
        .map(|c| c.as_str().to_owned())
}

#[test]
fn check_narrows_the_basic_type() {
    let whole = || Kind::Whole { min: 1, max: 7 };
    assert_eq!(checked(whole(), "+07"), Ok("7".to_owned()));
    assert_eq!(checked(whole(), "8"), Err(TypeProblem::OutOfRange));
    assert_eq!(checked(whole(), "x"), Err(TypeProblem::BadNumber));
    let choice = || Kind::Choice {
        keys: vec!["a".to_owned(), "Dark_2".to_owned()],
    };
    assert_eq!(checked(choice(), "Dark_2"), Ok("Dark_2".to_owned()));
    assert_eq!(checked(choice(), "b"), Err(TypeProblem::NotInList));
    assert_eq!(checked(Kind::Flag, "yes"), Ok("true".to_owned()));
    assert_eq!(checked(Kind::Language, "DE-at"), Ok("de-AT".to_owned()));
    assert_eq!(
        checked(Kind::Zone, "Mars/Olympus"),
        Err(TypeProblem::UnknownTimeZone)
    );
    let line = || Kind::Text { max_chars: 3 };
    assert_eq!(checked(line(), "abcd"), Err(TypeProblem::TooLong));
    assert_eq!(checked(line(), "a\nb"), Err(TypeProblem::Character));
}

#[test]
fn facade_goes_both_ways() {
    let old = Kind::Whole { min: 0, max: 9 };
    let kind = DeclaredKind::from(old.clone());
    assert_eq!(Kind::from(&kind), old);
    assert_eq!(kind.name().as_str(), "integer");
    assert!(kind.fits(&Value::Whole(9)));
    assert!(!kind.fits(&Value::Flag(true)));
    let written = Written::from(&Value::Whole(9));
    assert_eq!(
        kind.check(&written).map(|c| c.as_str().to_owned()),
        Ok("9".to_owned())
    );
}

fn file(extra: &str) -> String {
    format!(
        "version = \"0.1\"\n[[setting]]\nowner = \"fs.open\"\nkey = \"fs.open.x\"\n\
         schema = {{ type = \"boolean\", default = true }}\ngroup = \"open\"\n{extra}"
    )
}

#[test]
fn by_nature_sets_the_floor() {
    let floor = |extra: &str| {
        CatalogFile::parse(&file(extra), "t")
            .unwrap()
            .declarations()
            .unwrap()[0]
            .floor()
    };
    assert_eq!(floor(""), ProgramRule::May);
    assert_eq!(floor("by-nature = \"global\""), ProgramRule::GlobalOnly);
    for unknown in [
        "by-nature = \"may\"",
        "by-nature = true",
        "floor = \"global\"",
    ] {
        let e = CatalogFile::parse(&file(unknown), "t").unwrap_err();
        assert_eq!(name(&e), "catalog-invalid");
        assert_eq!(text(&e, "cause").as_deref(), Some("field"));
    }
}

#[test]
fn the_frontend_comes_from_the_data_file() {
    let shell = ShellSettings::new(
        vec!["s".to_owned()],
        "s".to_owned(),
        vec!["one".to_owned(), "two".to_owned()],
        "two".to_owned(),
    );
    let all = shell.declarations().unwrap();
    let d = all
        .iter()
        .find(|d| d.key.as_str() == "fs.shell.frontend")
        .unwrap();
    assert_eq!(d.default, Value::Choice("two".to_owned()));
    assert_eq!(
        d.kind,
        Kind::Choice {
            keys: vec!["one".to_owned(), "two".to_owned()]
        }
    );
    assert_eq!(d.floor(), ProgramRule::May);
}
