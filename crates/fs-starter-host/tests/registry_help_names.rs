//! A command's help text may be a NAME of a text object of the module (`"text": "workflow.help.get"`) that the module's packed texts
//! (`catalog/texts/`) answer in `en` and `de`, or the inline map `{"en", "de"}`. Both shapes are read from disk; every flaw is `command-help`.
//! The packed fixture `tests/data/help-names/catalog/texts` was packed ONCE with `fs-release pack-texts` (`fs-texts-pack` is not on the registry,
//! so the tests cannot pack): `workflow.help.get` = "Reads one workflow." / "Liest einen Ablauf.", `workflow.help.list` likewise.

use std::path::Path;

use fs_starter_host::registry::{Cause, Help, Refusal, Registry};

const FIXTURE: &str = "tests/data/help-names/catalog/texts";

fn commands(module: &str, helps: &[&str]) -> String {
    let list: Vec<String> = helps
        .iter()
        .zip(["workflow.get", "workflow.list"])
        .map(|(h, key)| {
            format!(
                r#"{{"capability":"{key}","access":"read","help":{{"topic":"t-{key}","text":{h}}}}}"#
            )
        })
        .collect();
    format!(
        r#"{{"module":"{module}","version":"0.1.0","contract_version":"0.0.1","contract":"{module}","scope":"own-contract","commands":[{}]}}"#,
        list.join(",")
    )
}

/// A modules folder with the module `workflow`, its commands, and (if `texts`) a copy of the packed fixture.
fn module(json: &str, texts: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let catalog = dir.path().join("workflow").join("catalog");
    std::fs::create_dir_all(&catalog).unwrap();
    std::fs::write(catalog.join("commands.json"), json).unwrap();
    if texts {
        let to = catalog.join("texts");
        std::fs::create_dir_all(&to).unwrap();
        for f in std::fs::read_dir(FIXTURE).unwrap().flatten() {
            std::fs::copy(f.path(), to.join(f.file_name())).unwrap();
        }
    }
    dir
}

fn load(root: &Path) -> (Registry, Vec<(String, Vec<Refusal>)>) {
    let mut r = Registry::new();
    let refused = r.load_bundled(root).unwrap();
    (r, refused)
}

fn helps(r: &Registry) -> Vec<Help> {
    r.entries().iter().filter_map(|e| e.help.clone()).collect()
}

fn help_refused(refused: &[(String, Vec<Refusal>)]) -> bool {
    refused.len() == 1 && refused[0].1 == vec![Refusal::Unreadable(Cause::CommandHelp)]
}

const GET: &str = r#""workflow.help.get""#;
const LIST: &str = r#""workflow.help.list""#;

#[test]
fn a_text_name_is_resolved_in_english_and_german_from_the_module_texts() {
    let dir = module(&commands("workflow", &[GET, LIST]), true);
    let (r, refused) = load(dir.path());
    assert!(refused.is_empty(), "{refused:?}");
    let h = helps(&r);
    assert_eq!(h[0].topic, "t-workflow.get");
    assert_eq!(h[0].en, "Reads one workflow.");
    assert_eq!(h[0].de, "Liest einen Ablauf.");
    assert_eq!(h[1].en, "Lists the workflows.");
    assert_eq!(h[1].de, "Listet die Abläufe auf.");
}

#[test]
fn german_is_not_a_copy_of_english() {
    // the mutant "resolve only en, copy it to de" is killed here
    let dir = module(&commands("workflow", &[GET]), true);
    let (r, _) = load(dir.path());
    let h = &helps(&r)[0];
    assert_ne!(h.de, h.en);
    assert_eq!(h.de, "Liest einen Ablauf.");
}

#[test]
fn the_inline_map_still_reads_and_both_shapes_may_mix() {
    let inline = r#"{"en":"e1","de":"d1"}"#;
    let dir = module(&commands("workflow", &[inline]), false);
    let (r, refused) = load(dir.path());
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(
        (helps(&r)[0].en.as_str(), helps(&r)[0].de.as_str()),
        ("e1", "d1")
    );
    let dir = module(&commands("workflow", &[inline, LIST]), true);
    let (r, refused) = load(dir.path());
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(helps(&r)[0].de, "d1");
    assert_eq!(helps(&r)[1].de, "Listet die Abläufe auf.");
}

#[test]
fn an_unknown_name_refuses_with_command_help() {
    let dir = module(&commands("workflow", &[r#""workflow.help.nope""#]), true);
    assert!(help_refused(&load(dir.path()).1));
}

#[test]
fn a_missing_language_refuses_with_command_help() {
    let dir = module(&commands("workflow", &[GET]), true);
    let texts = dir.path().join("workflow/catalog/texts");
    for f in std::fs::read_dir(&texts).unwrap().flatten() {
        if f.file_name().to_string_lossy().starts_with("de.") {
            std::fs::remove_file(f.path()).unwrap();
        }
    }
    assert!(help_refused(&load(dir.path()).1));
}

#[test]
fn a_missing_texts_folder_refuses_with_command_help() {
    let dir = module(&commands("workflow", &[GET]), false);
    assert!(help_refused(&load(dir.path()).1));
}

#[cfg(unix)] // a symlink is made with std::os::unix
#[test]
fn a_symlinked_texts_folder_refuses_with_command_help() {
    let dir = module(&commands("workflow", &[GET]), false);
    let real = dir.path().join("real-texts");
    std::fs::create_dir_all(&real).unwrap();
    for f in std::fs::read_dir(FIXTURE).unwrap().flatten() {
        std::fs::copy(f.path(), real.join(f.file_name())).unwrap();
    }
    std::os::unix::fs::symlink(&real, dir.path().join("workflow/catalog/texts")).unwrap();
    let (_, refused) = load(dir.path());
    // `real-texts` has no catalog/commands.json: not a module folder, so only `workflow` is refused
    assert!(help_refused(&refused), "{refused:?}");
}

#[cfg(unix)] // a symlink is made with std::os::unix
#[test]
fn a_symlinked_or_oversized_catalog_file_refuses_with_command_help() {
    let dir = module(&commands("workflow", &[GET]), true);
    let texts = dir.path().join("workflow/catalog/texts");
    let en = std::fs::read_dir(&texts)
        .unwrap()
        .flatten()
        .find(|f| f.file_name().to_string_lossy().starts_with("en."))
        .unwrap()
        .path();
    let big = dir.path().join("big");
    std::fs::write(&big, vec![0u8; 300 * 1024]).unwrap();
    std::fs::remove_file(&en).unwrap();
    std::os::unix::fs::symlink(&big, &en).unwrap();
    assert!(help_refused(&load(dir.path()).1), "symlink");
    std::fs::remove_file(&en).unwrap();
    std::fs::copy(&big, &en).unwrap();
    assert!(help_refused(&load(dir.path()).1), "too large");
}

/// A commands.json as a newer blueprint writes it: no `version`, no `scope`, help text names.
fn workflow_shaped(commands: &str) -> String {
    format!(
        r#"{{"module":"workflow","contract":"workflow","contract_version":"0.0.1","commands":{commands}}}"#
    )
}

fn one(help_text: &str) -> String {
    workflow_shaped(&format!(
        r#"[{{"capability":"workflow.get","access":"read","help":{{"topic":"t","text":{help_text}}}}}]"#
    ))
}

#[test]
fn a_workflow_shaped_file_without_version_and_scope_is_read() {
    let dir = module(&one(GET), true);
    let (r, refused) = load(dir.path());
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(helps(&r)[0].de, "Liest einen Ablauf.");
    let shown = r.entries().iter().find(|e| e.module == "workflow").unwrap();
    assert_eq!(
        shown.version, "0.0.1",
        "no version in the file: the contract version is shown"
    );
}

#[test]
fn version_and_scope_present_are_still_checked() {
    let with = |extra: &str| {
        let json = one(GET).replacen('{', &format!("{{{extra},"), 1);
        let dir = module(&json, true);
        load(dir.path()).1
    };
    assert!(with(r#""version":"0.x""#).len() == 1, "wrong version");
    assert!(with(r#""version":7"#).len() == 1, "version not a string");
    assert!(with(r#""scope":"all""#).len() == 1, "wrong scope");
    assert!(with(r#""scope":7"#).len() == 1, "scope not a string");
    assert_eq!(with(r#""version":"0.1.0","scope":"own-contract""#).len(), 0);
}

#[test]
fn a_sheet_only_module_with_an_empty_commands_list_is_valid_with_zero_items() {
    let json = r#"{"module":"workflow","contract":"workflow","contract_version":"0.1.0","commands":[],"kinds":[]}"#;
    let dir = module(json, false);
    let (r, refused) = load(dir.path());
    assert!(refused.is_empty(), "{refused:?}");
    assert!(r.entries().iter().all(|e| e.module != "workflow"));
}

#[test]
fn commands_that_is_not_a_list_is_refused() {
    for bad in ["{}", r#""x""#, "null", "7"] {
        let dir = module(&workflow_shaped(bad), false);
        let refused = load(dir.path()).1;
        assert_eq!(
            refused[0].1,
            vec![Refusal::Unreadable(Cause::Commands)],
            "{bad}"
        );
    }
    let no_key = r#"{"module":"workflow","contract":"workflow","contract_version":"0.0.1"}"#;
    let dir = module(no_key, false);
    assert_eq!(
        load(dir.path()).1[0].1,
        vec![Refusal::Unreadable(Cause::Commands)]
    );
}

#[test]
fn a_text_that_is_neither_a_name_nor_a_map_with_both_languages_is_refused() {
    for bad in [
        "7",
        "null",
        "true",
        "[]",
        r#"["en","de"]"#,
        "{}",
        r#"{"de":"d"}"#,
        r#"{"en":"e"}"#,
        r#"{"en":"e","de":7}"#,
    ] {
        let dir = module(&one(bad), true);
        assert!(help_refused(&load(dir.path()).1), "{bad}");
    }
}

#[test]
fn an_unknown_name_gives_the_code_never_a_raw_key_or_a_blank() {
    let dir = module(&one(r#""workflow.help.nope""#), true);
    let refused = load(dir.path()).1;
    assert_eq!(refused[0].1, vec![Refusal::Unreadable(Cause::CommandHelp)]);
    assert_eq!(
        refused[0].1[0].to_string(),
        "command-set-unreadable: command-help"
    );
    let blank = module(&one(r#""""#), true);
    assert!(help_refused(&load(blank.path()).1));
}
