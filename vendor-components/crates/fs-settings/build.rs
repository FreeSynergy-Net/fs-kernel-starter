//! Writes the derived-key lines of the text objects that `catalog/settings.toml` names (see `src/texts.rs`).
//!
//! Pattern: Adapter – the text objects are the one source; the keys are made from them.

use std::fmt::Write;
use std::{env, fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=catalog");
    let read = |file: &str| fs::read_to_string(file).expect(file);
    let catalog: toml::Table = read("catalog/settings.toml").parse().expect("TOML");
    let texts: serde_json::Value =
        serde_json::from_str(&read("catalog/texts.as2.json")).expect("JSON");
    let items = texts["items"].as_array().expect("items");
    let out = env::var("OUT_DIR").expect("OUT_DIR");
    for language in ["en", "de"] {
        let mut lines = String::new();
        for setting in catalog["setting"].as_array().expect("setting") {
            let key = setting["key"].as_str().expect("key").replace('.', "-");
            let mut line = |id: String, name: Option<&toml::Value>| {
                // a name of another set (`common.*`) or a missing language has no line; the tests ask for every one
                let said = name.and_then(toml::Value::as_str).and_then(|name| {
                    let item = items.iter().find(|i| i["id"] == name)?;
                    item["contentMap"][language].as_str()
                });
                if let Some(said) = said {
                    assert!(!said.contains(['{', '}', '\\', '\n']), "{id}: not plain");
                    writeln!(lines, "{id} = {said}").expect("a string");
                }
            };
            line(format!("setting-label-{key}"), setting.get("label"));
            line(format!("setting-about-{key}"), setting.get("about"));
            let choices = setting.get("choice-texts").and_then(toml::Value::as_table);
            for (choice, name) in choices.into_iter().flatten() {
                line(format!("setting-choice-{key}-{choice}"), Some(name));
            }
        }
        let file = Path::new(&out).join(format!("named.{language}.mf2"));
        fs::write(file, lines).expect("OUT_DIR is writable");
    }
}
