//! The descriptors of the built-in styles: `themes/styles/<name>/theme.toml`, the folders a package installs under
//! `/usr/share/freesynergy/themes/styles/`, and the only source of the names.
//!
//! Pattern: none (tests). Against the public API and the shipped files only.

use std::collections::BTreeMap;
use std::path::Path;

use fs_components_styles::{MemoryRegistry, StyleId, StyleName, style};

/// Folder name to descriptor, as the settings module lists them: the folders directly below.
fn shipped() -> BTreeMap<String, toml::Table> {
    let themes = Path::new(env!("CARGO_MANIFEST_DIR")).join("themes/styles");
    std::fs::read_dir(themes)
        .unwrap()
        .map(Result::unwrap)
        .filter(|e| e.path().is_dir())
        .map(|e| {
            let text = std::fs::read_to_string(e.path().join("theme.toml")).unwrap();
            (e.file_name().into_string().unwrap(), text.parse().unwrap())
        })
        .collect()
}

#[test]
fn every_folder_describes_one_built_in_style_under_its_own_name() {
    let all = shipped();
    let folders: Vec<&str> = all.keys().map(String::as_str).collect();
    assert_eq!(folders, ["admin", "apple", "craft", "simple", "windows"]);
    for (name, d) in &all {
        assert_eq!(d["id"].as_str(), Some(name.as_str()), "{name}: id");
        let text = format!("style.{name}");
        assert_eq!(d["text"].as_str(), Some(text.as_str()), "{name}: text");
        assert_eq!(d["rules"].as_str(), Some("built-in"), "{name}: rules");
    }
}

#[test]
fn the_names_that_can_be_chosen_are_those_of_the_descriptors_in_the_fixed_order() {
    let names: Vec<String> = StyleName::all(&MemoryRegistry::default())
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(names, ["admin", "simple", "apple", "windows", "craft"]);
    for id in StyleId::ALL {
        assert!(shipped().contains_key(id.name()));
        assert_eq!(style(id).id, id);
        assert_eq!(style(id).name, id.name());
    }
}
