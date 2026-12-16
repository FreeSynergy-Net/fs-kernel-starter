//! SN-7: the shell's declarations name text objects, in English and German; the derived keys are the way for a
//! package without names.
mod support;

use fs_components_words::{
    Args, CommonTexts, Said, Templates, TextId, Words, add_texts, common_texts,
};
use fs_settings::{
    Declaration, Declares, GroupId, Kind, TEXT_DE, TEXT_EN, Value, add_setting_texts,
};
use fs_types::{BasicValue, CommonSets, Language, LanguageChain, ObjectName, Surroundings};
use support::shell;

/// Owner words that know nothing: what is read then comes from a text object.
struct Nothing;

impl Words for Nothing {
    fn say(&self, id: &TextId, _: &Args) -> Said {
        Said::missing(id)
    }
}

/// Owner words that know every key.
struct ByKey;

impl Words for ByKey {
    fn say(&self, id: &TextId, _: &Args) -> Said {
        Said::found(id, "by key")
    }
}

fn around(language: &str) -> Surroundings {
    let mut set: CommonTexts = common_texts().unwrap();
    add_setting_texts(&mut set).unwrap();
    for style in ["admin", "simple"] {
        let file = format!(
            r#"{{"items":[{{"type":"fs:Text","id":"style.{style}","summary":"s","contentMap":{{"en":"{style}","de":"{style}"}}}}]}}"#
        );
        add_texts(&mut set, &file, &Templates).unwrap();
    }
    let chain = LanguageChain::new(vec![Language::parse(language).unwrap()]);
    Surroundings::new(chain, CommonSets::default().with(set))
}

/// Every word of the shell and look settings is there in both languages, as a text object and under its derived key.
#[test]
fn shell_words_are_objects_in_both_languages() {
    let en = around("en");
    let de = around("de");
    for d in shell().declarations().unwrap() {
        if d.key.as_str() == "fs.time.zone" {
            continue;
        }
        let mut words = vec![
            (d.label_text(), d.label_key()),
            (d.about_text(), d.about_key()),
        ];
        // the choices of styles and frontends are what is installed; their words come with them
        if !["fs.look.style", "fs.shell.frontend"].contains(&d.key.as_str()) {
            for (value, text) in d.choice_texts() {
                let Value::Choice(choice) = value else {
                    panic!("a choice")
                };
                words.push((text, d.choice_key(&choice)));
            }
        }
        for (text, key) in words {
            for (reader, file) in [(&en, TEXT_EN), (&de, TEXT_DE)] {
                let said = text.said(reader, &Nothing);
                assert!(said.is_found(), "{key}");
                let line = format!("{key} = {}", said.text());
                assert!(file.lines().any(|l| l == line), "{line}");
            }
            // a language that fell back would answer in English: the German file must hold its own line
            assert!(
                TEXT_DE.lines().any(|l| l.starts_with(&format!("{key} ="))),
                "{key}"
            );
        }
    }
}

/// German is German, not the English fallback.
#[test]
fn the_labels_differ_by_language() {
    let list = shell().declarations().unwrap();
    for d in list
        .iter()
        .filter(|d| d.key.as_str() != "fs.shell.frontend")
    {
        if d.key.as_str() == "fs.time.zone" {
            continue;
        }
        let en = d.label_text().said(&around("en"), &Nothing);
        let de = d.label_text().said(&around("de"), &Nothing);
        assert_ne!(en.text(), de.text(), "{}", d.key.as_str());
    }
}

/// A style choice is named by the `text` of its descriptor, `style.<name>`.
#[test]
fn a_style_choice_is_named_by_its_prefix() {
    let list = shell().declarations().unwrap();
    let style = list
        .iter()
        .find(|d| d.key.as_str() == "fs.look.style")
        .unwrap();
    let choices = style.choice_texts();
    let found = choices
        .iter()
        .filter(|(_, t)| t.said(&around("en"), &Nothing).is_found())
        .count();
    assert!(found > 0, "{choices:?}");
}

/// A shared word by its name; a package without names, or with a name nobody brought, is read by the derived key.
#[test]
fn common_words_by_name_and_keys_as_fallback() {
    let key = fs_settings::SettingKey::parse("fs.probe.name").unwrap();
    let plain = Declaration::new(
        key,
        Kind::Flag,
        Value::Flag(false),
        GroupId::new("look").unwrap(),
    );
    assert_eq!(
        plain.label_text().said(&around("de"), &ByKey).text(),
        "by key"
    );
    let name = |t| ObjectName::parse(t).unwrap();
    let shared = plain
        .clone()
        .named(name("common.name"), name("probe.nobody"));
    assert_eq!(
        shared.label_text().said(&around("de"), &Nothing).text(),
        "Name"
    );
    assert_eq!(
        shared.about_text().said(&around("de"), &ByKey).text(),
        "by key"
    );
    assert!(!shared.about_text().said(&around("de"), &Nothing).is_found());
}
