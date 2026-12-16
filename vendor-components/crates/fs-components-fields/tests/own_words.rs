//! The guard of the fields' own sentences: a problem, hint, notice or value word that is defined has a sentence in en AND de.
//!
//! Pattern: keines genau (nearest: Test Fixture) - the key list of the crate against its two language files and its own sources.

use std::path::Path;

use fs_components_fields::words::{FieldWords, TEXTS};
use fs_components_fields::{KeysAsText, Say};

/// The files themselves are read: the lookup would fall back from German to English and hide a missing sentence.
#[test]
fn every_defined_key_has_a_sentence_in_both_language_files() {
    for source in TEXTS {
        for key in FieldWords::keys() {
            let start = format!("{key} = ");
            assert!(
                source.text.lines().any(|line| line.starts_with(&start)),
                "{}: no sentence for {key}",
                source.language
            );
        }
    }
    assert_eq!(fs_components_mf2::check_pairs(TEXTS), Vec::<String>::new());
}

/// A key written out in a view or a kind is part of the list.
#[test]
fn every_key_written_in_the_sources_is_in_the_list() {
    let keys = FieldWords::keys();
    let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let mut seen = 0;
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for literal in text.split('"').filter(|l| is_key(l)) {
                    seen += 1;
                    assert!(
                        keys.iter().any(|k| k == literal),
                        "{}: {literal}",
                        path.display()
                    );
                }
            }
        }
    }
    assert!(seen > 30, "only {seen} keys found: the scan is broken");
}

fn is_key(literal: &str) -> bool {
    ["problem.", "hint.", "notice.", "value."]
        .iter()
        .any(|p| literal.starts_with(p) && literal.len() > p.len())
        && literal
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

#[test]
fn the_hosts_sentence_wins_and_an_unknown_key_stays() {
    let words = FieldWords::default();
    let host = |_: &str| "from the host".to_owned();
    assert_eq!(words.said(&host, "problem.incomplete"), "from the host");
    assert_ne!(
        words.said(&KeysAsText, "problem.incomplete"),
        "problem.incomplete"
    );
    assert_eq!(words.say("nobody.knows"), "nobody.knows");
}
