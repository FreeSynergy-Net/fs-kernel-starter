//! The shared words: every one has English and German and a meaning, and is asked for by its name.

use fs_components_words::{Common, Readable, Templates, common_texts, read_texts};
use fs_types::{
    BasicValue, CommonSets, Language, LanguageChain, Lookup, ObjectName, Required, Surroundings,
    Variants,
};

const FILE: &str = include_str!("../texts/common.as2.json");

fn language(tag: &str) -> Language {
    Language::parse(tag).unwrap()
}

fn name(written: &str) -> ObjectName {
    ObjectName::parse(written).unwrap()
}

fn around(tag: &str) -> Surroundings {
    Surroundings::new(
        LanguageChain::new(vec![language(tag)]),
        CommonSets::default().with(common_texts().unwrap()),
    )
}

/// The names as the file gives them.
fn names() -> Vec<ObjectName> {
    let file: serde_json::Value = serde_json::from_str(FILE).unwrap();
    file["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| name(entry["id"].as_str().unwrap()))
        .collect()
}

#[test]
fn every_shared_word_has_the_release_languages_and_a_meaning() {
    let texts = common_texts().unwrap();
    let required = Required::new(vec![language("en"), language("de")]);
    assert!(names().len() >= 30);
    for name in names() {
        assert_eq!(name.namespace().as_str(), "common", "{name}");
        let Lookup::Found(message) = texts.find(&name) else {
            panic!("{name} is not in the set");
        };
        assert!(message.covers(&required).is_complete(), "{name}");
        assert!(!message.meaning().is_empty(), "{name}");
        // The same words in the template language and in MessageFormat 2.
        for tag in ["en", "de"] {
            let written = message.show(&around(tag)).value().unwrap().as_str();
            assert!(!written.contains(['{', '}', '#', '\\']), "{name}");
        }
    }
}

#[test]
fn a_word_is_asked_for_by_its_name_in_the_readers_language() {
    let word = Common::new(name("common.name"));
    assert_eq!(word.said(&around("de-AT")).text(), "Name");
    let cancel = Common::new(name("common.cancel"));
    assert_eq!(cancel.said(&around("de")).text(), "Abbrechen");
    assert_eq!(cancel.said(&around("en")).text(), "Cancel");
}

#[test]
fn an_unknown_name_shows_itself_and_keeps_the_near_names() {
    let said = Common::new(name("common.cancle")).said(&around("de"));
    assert_eq!((said.text(), said.is_found()), ("common.cancle", false));
    assert!(said.nearest().contains(&name("common.cancel")));
    let found = Common::new(name("common.cancel")).said(&around("de"));
    assert_eq!(found.nearest(), []);
}

#[test]
fn a_broken_file_is_refused_and_names_the_entry() {
    let entry = |id: &str, map: &str| {
        format!(r#"{{"type":"fs:Text","id":"{id}","summary":"m","contentMap":{map}}}"#)
    };
    let refused = |items: &[String]| {
        let file = format!(r#"{{"items":[{}]}}"#, items.join(","));
        read_texts(&file, &Templates).unwrap_err().to_string()
    };
    let ok = entry("common.a", r#"{"en":"A"}"#);
    assert!(refused(&[ok.clone(), ok]).starts_with("common.a:"));
    assert!(refused(&[entry("common.b", "{}")]).starts_with("common.b:"));
    assert!(refused(&[entry("common.c", r#"{"en":" "}"#)]).starts_with("common.c:"));
    assert!(refused(&[entry("Nope", r#"{"en":"A"}"#)]).starts_with("Nope:"));
    assert!(read_texts("[", &Templates).is_err());
}

#[test]
fn the_not_set_up_yet_word_is_there_once_in_both_languages() {
    let listed = names();
    let this = name("common.not-set-up-yet");
    assert_eq!(listed.iter().filter(|n| **n == this).count(), 1);
    let said = Common::new(this);
    assert!(
        said.said(&around("en"))
            .text()
            .starts_with("This is not set up yet.")
    );
    assert!(
        said.said(&around("de"))
            .text()
            .starts_with("Das ist noch nicht eingerichtet.")
    );
    assert!(said.said(&around("en")).is_found() && said.said(&around("de")).is_found());
}
