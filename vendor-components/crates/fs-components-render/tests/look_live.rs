//! The whole way of a look setting inside one process, without a window and without a person: the value is WRITTEN to a settings store
//! (as the settings program does), `Settings::refresh` tells the observer `StyleFollows` (as the shell does), and what the window reads
//! (the theme tokens of Blinc, the style in use, the block sheet of the style) is DIFFERENT for every style of `StyleId::ALL` and for
//! light against dark.
//!
//! Proven: the setting changes the resolved style and scheme tokens, each style differs from every other, light differs from dark
//! (Craft is dark by nature, so its two are equal). Not proven here: pixels of a real window (see `look_live_pixels`, skipped without
//! a graphics adapter) and the installed package.
//!
//! One test body: the theme and the style in use are process wide.

use std::collections::BTreeSet;
use std::sync::Arc;

use blinc_theme::{ColorScheme, ColorToken, ThemeState};
use fs_components_render::{StyleFollows, chosen_style};
use fs_components_styles::styles::block_tokens;
use fs_components_styles::{StyleId, current_style, style};
use fs_settings::{
    Catalog, Declares, MemoryStore, NoSystem, Place, ProgramName, Raw, SCHEME, STYLE, Scope,
    Settings, SettingsStore, ShellSettings,
};

fn key((owner, name): (&str, &str)) -> fs_settings::SettingKey {
    fs_settings::SettingKey::new(
        &fs_settings::Owner::new(fs_settings::OwnerKind::Framework, owner).expect("owner"),
        name,
    )
    .expect("key")
}

fn write(store: &MemoryStore, which: (&str, &str), word: &str) {
    store
        .write(
            &Scope::General,
            Place::Profile,
            0,
            &key(which),
            Some(&Raw::Str(word.to_owned())),
        )
        .expect("written");
}

/// What a window reads: colours of the theme, the scheme, the style in use and the block tokens of that style.
fn fingerprint() -> String {
    let theme = ThemeState::get();
    let tokens = [
        ColorToken::Primary,
        ColorToken::Background,
        ColorToken::Surface,
        ColorToken::TextPrimary,
        ColorToken::Border,
    ]
    .map(|t| {
        let c = theme.color(t);
        format!("{:.3},{:.3},{:.3}", c.r, c.g, c.b)
    });
    format!(
        "{:?}|{:?}|{}|{}",
        theme.scheme(),
        current_style(),
        tokens.join(";"),
        block_tokens::sheet(style(current_style()))
    )
}

#[test]
fn the_setting_changes_what_the_window_reads_for_every_style_and_both_schemes() {
    let names: Vec<String> = StyleId::ALL.iter().map(|s| s.name().to_owned()).collect();
    let declared = ShellSettings::new(
        names.clone(),
        "admin".to_owned(),
        Vec::new(),
        "standard".to_owned(),
    )
    .declarations()
    .expect("declarations");
    let store = MemoryStore::default();
    let settings = Settings::open(
        ProgramName::new("tasks").expect("program"),
        Catalog::of(declared).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    );
    let follows = Arc::new(StyleFollows::new("", false));
    settings.observe(follows.clone());
    // the window starts on admin / light
    follows.apply(
        &format!("fs.{}.{}", STYLE.0, STYLE.1),
        &fs_settings::Value::Choice("admin".into()),
    );
    follows.apply(
        &format!("fs.{}.{}", SCHEME.0, SCHEME.1),
        &fs_settings::Value::Choice("light".into()),
    );
    assert_eq!(chosen_style(), Some(StyleId::Admin));

    let mut light = BTreeSet::new();
    let mut dark = BTreeSet::new();
    for id in StyleId::ALL {
        for (scheme, seen) in [("light", &mut light), ("dark", &mut dark)] {
            write(&store, STYLE, id.name());
            write(&store, SCHEME, scheme);
            let changes = settings.refresh();
            assert!(
                changes.iter().any(
                    |c| c.key.as_str() == "fs.look.style" || c.key.as_str() == "fs.look.scheme"
                ) || (id == StyleId::Admin && scheme == "light"),
                "{id:?}/{scheme}: the setting reached the observer: {changes:?}"
            );
            assert_eq!(current_style(), id, "{id:?}/{scheme}: style in use");
            let want = if scheme == "dark" || id == StyleId::Craft {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            };
            assert_eq!(ThemeState::get().scheme(), want, "{id:?}/{scheme}: scheme");
            assert!(
                seen.insert(fingerprint()),
                "{id:?}/{scheme}: draws like another style of the same scheme"
            );
        }
    }
    assert_eq!(
        light.len(),
        StyleId::ALL.len(),
        "every style differs in light"
    );
    assert_eq!(
        dark.len(),
        StyleId::ALL.len(),
        "every style differs in dark"
    );
    // light against dark: no style looks the same in both, except Craft which is dark by nature
    for id in StyleId::ALL {
        write(&store, STYLE, id.name());
        write(&store, SCHEME, "light");
        settings.refresh();
        let l = fingerprint();
        write(&store, SCHEME, "dark");
        settings.refresh();
        let d = fingerprint();
        if id == StyleId::Craft {
            assert_eq!(l, d, "Craft is dark either way");
        } else {
            assert_ne!(l, d, "{id:?}: light and dark differ");
        }
    }
}
