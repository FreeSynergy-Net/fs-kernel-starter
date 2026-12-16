//! The text kinds of the base: they read in the reader's language, tell the fallback, and keep the rules of `Variants`.

use std::sync::Arc;

use fs_components_words::{
    Args, Catalog, Chosen, Common, CommonTexts, EnglishPlural, Extends, LanguageSource, Locale,
    Message, Pattern, Readable, Sentence, TextId,
};
use fs_types::kit::variants::run;
use fs_types::{
    BasicValue, CommonSets, Language, LanguageChain, Line, ObjectName, Reason, Surroundings, Text,
    TextObject, Translated, Used,
};

fn language(tag: &str) -> Language {
    Language::parse(tag).unwrap()
}

fn name(written: &str) -> ObjectName {
    ObjectName::parse(written).unwrap()
}

fn message(written: &str, texts: &[(&str, &str)]) -> Message {
    let mut values = Translated::default();
    for (tag, text) in texts {
        values.set(Some(language(tag)), Pattern::parse(text).unwrap());
    }
    let meaning = Line::plain(Text::parse("meaning").unwrap());
    Message::new(TextObject::new(name(written), values), meaning)
}

fn cancel() -> Message {
    message("common.cancel", &[("en", "Cancel"), ("de", "Abbrechen")])
}

fn around(tags: &[&str], common: CommonSets) -> Surroundings {
    Surroundings::new(
        LanguageChain::new(tags.iter().map(|t| language(t)).collect()),
        common,
    )
}

fn shared() -> CommonSets {
    let mut texts = CommonTexts::default();
    texts.add(cancel()).unwrap();
    CommonSets::default().with(texts)
}

fn samples() -> Vec<Surroundings> {
    [&["de"][..], &["de-AT"], &["fr"], &["fr", "de"], &["en"]]
        .iter()
        .map(|tags| around(tags, shared()))
        .collect()
}

fn extends() -> Extends {
    let mut texts = CommonTexts::default();
    let base = texts.add(cancel()).unwrap();
    let own = message("files.cancel-copy", &[("de", "Kopieren abbrechen")]);
    Extends::new(
        &base,
        &texts,
        own,
        Reason::parse("says what stops").unwrap(),
    )
    .unwrap()
}

#[test]
fn the_text_kinds_keep_the_rules_of_the_base() {
    assert_eq!(run(&cancel(), &samples()), vec![]);
    assert_eq!(run(&extends(), &samples()), vec![]);
}

#[test]
fn a_shared_text_is_read_in_the_readers_language_and_a_fallback_is_told() {
    let common = Common::new(name("common.cancel"));
    assert_eq!(
        common.said(&around(&["de-AT"], shared())).text(),
        "Abbrechen"
    );
    assert_eq!(common.said(&around(&["en"], shared())).text(), "Cancel");
    let french = common.read(&around(&["fr", "en"], shared()));
    assert_eq!(french.value().unwrap().text(), "Cancel");
    assert_eq!(french.fallback().unwrap().used(), &language("en"));
}

#[test]
fn an_unknown_name_is_missing_and_shows_itself() {
    let common = Common::new(name("common.nothing"));
    let around = around(&["de"], shared());
    assert_eq!(*common.read(&around).used(), Used::Missing);
    assert_eq!(common.said(&around).text(), "common.nothing");
    assert!(!common.said(&around).is_found());
}

#[test]
fn an_override_wins_where_it_has_words_and_delegates_elsewhere() {
    let text = extends();
    assert_eq!(
        text.said(&around(&["de"], shared())).text(),
        "Kopieren abbrechen"
    );
    assert_eq!(text.said(&around(&["en"], shared())).text(), "Cancel");
}

#[test]
fn a_sentence_fills_the_pattern_of_the_chosen_language() {
    let files = Arc::new(message(
        "files.deleted",
        &[
            ("en", "{n, plural, one {# file} other {# files}} deleted"),
            (
                "de",
                "{n, plural, one {# Datei} other {# Dateien}} gelöscht",
            ),
        ],
    ));
    let two = Sentence::new(Arc::clone(&files), Args::new().count("n", 2));
    assert_eq!(
        two.said(&around(&["de"], shared())).text(),
        "2 Dateien gelöscht"
    );
    let unfilled = Sentence::new(files, Args::new());
    let said = unfilled.said(&around(&["de"], shared()));
    assert_eq!((said.text(), said.is_found()), ("files.deleted", false));
}

#[test]
fn a_catalogued_pattern_is_filled_by_its_catalog_under_its_own_identifier() {
    let words = Catalog::from_table(EnglishPlural, &[("cat.id", "from the catalog")]);
    let pattern = Pattern::catalogued("source", TextId::new("cat.id"), Arc::new(words));
    let said = pattern.fill(&TextId::new("other.name"), &Args::new());
    assert_eq!(said.text(), "from the catalog");
    assert_eq!(pattern.as_str(), "source");
}

#[test]
fn a_blank_or_broken_template_is_refused() {
    assert!(Pattern::parse("  ").is_err());
    assert!(Pattern::parse("{n, plural,").is_err());
}

#[test]
fn a_plain_line_is_readable() {
    let mut line = Line::default();
    line.set(Some(language("de")), Text::parse("Kalender").unwrap());
    assert_eq!(line.said(&around(&["de"], shared())).text(), "Kalender");
    assert_eq!(
        Line::default().said(&around(&["de"], shared())).text(),
        "(no id)"
    );
}

#[test]
fn the_chosen_language_leads_the_chain_and_a_mere_fallback_does_not() {
    let chosen = |tag: &str, source| Chosen {
        locale: Locale::parse(tag).unwrap(),
        source,
    };
    let then = [language("en")];
    assert_eq!(
        chosen("de-AT", LanguageSource::Shared)
            .languages(&then)
            .wanted(),
        [language("de-AT"), language("en")]
    );
    let none = chosen("en", LanguageSource::Fallback);
    assert_eq!(none.languages(&[language("de")]).wanted(), [language("de")]);
}
