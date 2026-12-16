//! The declared look settings and the reader are one thing: every choice the shell declares for `fs.look.style` and
//! `fs.look.scheme` is taken by `StyleFollows` (own test file: the style in use is process wide).
//!
//! Pattern: Characterization test of a [`Declares`] object against its reader.

use fs_components_render::{StyleFollows, set_style};
use fs_components_styles::StyleId;
use fs_settings::Value;

fn choice(s: &str) -> Value {
    Value::Choice(s.to_owned())
}

/// Every declared choice is taken by the reader, so no declared row is label-only. (`theme` and `color-scheme` are not declared: they were duplicates.)
#[test]
fn every_declared_look_choice_has_the_reader_that_applies_it() {
    use fs_settings::{Declares, ShellSettings};

    let styles: Vec<String> = StyleId::ALL.iter().map(|s| s.name().to_owned()).collect();
    let shell = ShellSettings::new(
        styles.clone(),
        "admin".to_owned(),
        vec![],
        "standard".to_owned(),
    );
    let declared = shell.declarations().unwrap();
    let look = |key: &str| {
        let found = declared.iter().find(|d| d.key.as_str() == key);
        found.unwrap_or_else(|| panic!("{key} is declared")).clone()
    };
    for key in ["fs.look.style", "fs.look.scheme"] {
        let kind = look(key).kind;
        let keys = kind
            .choices()
            .unwrap_or_else(|| panic!("{key} is a choice"));
        assert_ne!(keys.len(), 0, "{key} offers choices");
        let follows = StyleFollows::new("", false);
        for name in keys {
            assert!(
                follows.apply(key, &choice(name)),
                "{key} = {name} is declared but the reader refuses it"
            );
        }
    }
    for dropped in ["fs.look.theme", "fs.look.color-scheme"] {
        assert!(
            declared.iter().all(|d| d.key.as_str() != dropped),
            "{dropped} is a duplicate and stays undeclared"
        );
    }
    set_style(StyleId::Admin, false, "");
}
