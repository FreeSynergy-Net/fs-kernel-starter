//! A `MessageFormat` 2 message of a language map is filled by `mf2`.

use fs_components_mf2::Mf2Patterns;
use fs_components_words::{Args, Common, Readable, Sentence, read_texts};
use fs_types::{BasicValue, CommonSets, Language, LanguageChain, Lookup, ObjectName, Surroundings};

const FILE: &str = r#"{"items":[{"type":"fs:Text","id":"files.deleted","summary":"after deleting","contentMap":{
  "en":".input {$n :number} .match $n one {{{$n} file}} * {{{$n} files}}",
  "de":".input {$n :number} .match $n one {{{$n} Datei}} * {{{$n} Dateien}}"}}]}"#;

fn around(tag: &str, common: CommonSets) -> Surroundings {
    let language = Language::parse(tag).unwrap();
    Surroundings::new(LanguageChain::new(vec![language]), common)
}

#[test]
fn a_message_of_a_map_is_filled_with_its_values_and_plural() {
    let texts = read_texts(FILE, &Mf2Patterns).unwrap();
    let Lookup::Found(message) = texts.find(&ObjectName::parse("files.deleted").unwrap()) else {
        panic!("not read");
    };
    let two = Sentence::new(message, Args::new().count("n", 2));
    let said = two.said(&around("de", CommonSets::default()));
    assert_eq!(said.text(), "2 Dateien");
}

#[test]
fn a_broken_message_is_refused() {
    let broken = FILE.replace("{{{$n} Datei}}", "{{{$n} Datei");
    assert!(read_texts(&broken, &Mf2Patterns).is_err());
}

#[test]
fn the_shared_words_read_the_same_through_mf2() {
    let file = include_str!("../../fs-components-words/texts/common.as2.json");
    let texts = read_texts(file, &Mf2Patterns).unwrap();
    let around = around("de", CommonSets::default().with(texts));
    let cancel = Common::new(ObjectName::parse("common.cancel").unwrap());
    assert_eq!(cancel.said(&around).text(), "Abbrechen");
}
