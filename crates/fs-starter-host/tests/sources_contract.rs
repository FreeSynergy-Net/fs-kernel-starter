//! A need of a description is compared with `contract_version` of the module's catalog, not with its package `version`; a catalog
//! without it is refused as too old. Mutants: compare `version`; fall back to `version`; ignore a broken `contract_version`.

mod support;
use std::path::Path;

use fs_forms_run::Sources;

use fs_starter_host::registry::SystemPackaged;
use fs_starter_host::sources::{Limits, Modules, StarterSources};
use support::install::{GOOD_FORMS, commands};

const NEED: &str = "planning@>=0.1.0, <0.2.0";

/// The sources over one bundled module `planning`; `contract` is the JSON value of `contract_version`, `None` leaves the key out.
fn sources(package: &str, contract: Option<&str>) -> (tempfile::TempDir, StarterSources) {
    let dir = tempfile::tempdir().unwrap();
    let catalog = dir.path().join("planning").join("catalog");
    std::fs::create_dir_all(&catalog).unwrap();
    let key = format!("\"contract_version\":\"{package}\",");
    let value = contract.map(|v| format!("\"contract_version\":{v},"));
    let text = commands("planning", package).replacen(&key, &value.unwrap_or_default(), 1);
    std::fs::write(catalog.join("commands.json"), text).unwrap();
    std::fs::write(catalog.join("forms.json"), GOOD_FORMS).unwrap();
    let modules = Modules::load(
        dir.path(),
        Path::new("/nonexistent"),
        &SystemPackaged::new(),
    );
    (dir, StarterSources::new(modules, Limits::default()))
}

/// The line of the refusal, `None` when the need is met.
fn refusal(s: &StarterSources) -> Option<String> {
    s.declared(NEED)
        .err()
        .map(|c| fs_starter_host::sources::line(&c))
}

#[test]
fn a_new_package_is_accepted_by_its_contract_version() {
    let (_dir, s) = sources("0.4.0", Some("\"0.1.1\""));
    assert_eq!(refusal(&s), None);
    let known = s.modules().find("planning").unwrap();
    assert_eq!(
        known.version.to_string(),
        "0.4.0",
        "the package version stays"
    );
    assert_eq!(known.contract_version.to_string(), "0.1.1");
}

#[test]
fn a_contract_outside_the_range_is_refused_whatever_the_package_says() {
    // the package version is inside the range: only the contract version can be the reason
    let (_dir, s) = sources("0.1.5", Some("\"0.2.0\""));
    let line = refusal(&s).expect("refused");
    for word in ["host-notice-data-contract", "0.1.5", "0.2.0"] {
        assert!(line.contains(word), "{word}: {line}");
    }
    assert!(
        !line.contains("fs-module-planning"),
        "the program is old: {line}"
    );
}

#[test]
fn a_contract_below_the_range_names_the_package_to_update() {
    let (_dir, s) = sources("0.4.0", Some("\"0.0.9\""));
    let line = refusal(&s).expect("refused");
    assert!(line.contains("fs-module-planning"), "{line}");
}

#[test]
fn a_catalog_without_contract_version_is_refused_as_too_old() {
    // a package version inside the range does not help: there is no fallback
    let (_dir, s) = sources("0.1.1", None);
    assert!(s.modules().find("planning").is_none());
    let line = refusal(&s).expect("refused");
    for word in ["host-notice-module-too-old", "fs-module-planning", "update"] {
        assert!(line.contains(word), "{word}: {line}");
    }
}

#[test]
fn a_contract_version_that_cannot_be_read_refuses_the_module() {
    for bad in ["\"0.1\"", "1", "null"] {
        let (_dir, s) = sources("0.4.0", Some(bad));
        assert!(s.modules().find("planning").is_none(), "{bad}");
        let line = refusal(&s).expect(bad);
        assert!(line.contains("contract_version"), "{bad}: {line}");
    }
}

#[test]
fn the_window_says_in_a_sentence_that_the_module_is_too_old() {
    let (_dir, s) = sources("0.1.1", None);
    let records = Sources::connect(&s, NEED, None, Path::new("")).expect("records that say why");
    let said = records.unavailable().expect("a sentence");
    // the language is the one of the session
    assert!(
        [
            "The module planning is too old, please update it",
            "Das module planning ist zu alt, bitte aktualisiere es",
        ]
        .contains(&said.as_str()),
        "{said}"
    );
}
