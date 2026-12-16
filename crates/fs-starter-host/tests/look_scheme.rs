//! Light or dark: the value stored under the key of the shared catalog (`fs.look.scheme`, what the settings write) reaches the window
//! host as `--color-scheme`, for all programs and for one program only; reset, the system decides again.
//!
//! Pattern: Adapter test (settings in, words of the window host out) over `MemoryStore` and `MemoryRegistry`.
use std::sync::Arc;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin};
use fs_settings::{
    MemoryStore, NoSystem, Place, ProgramName, Raw, SCHEME, Scope, Settings, SettingsStore,
};
use fs_starter::StarterSettings;
use fs_starter_host::look::{Wanted, hand_over, resolve};
use fs_starter_host::look_read::{catalog_with_look, read_layers};

/// The words the window host gets for what is stored, read the way a start reads it.
fn scheme_words(store: &MemoryStore) -> Vec<String> {
    let registry = MemoryRegistry::new(Origin::System);
    let settings = Settings::open(
        ProgramName::new("tasks").expect("program"),
        catalog_with_look(&registry).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    );
    let (program, global) = read_layers(&settings);
    let wanted = Wanted {
        program,
        global,
        ..Wanted::default()
    };
    let (words, _) = hand_over(&[], &resolve(&wanted, &registry), &|_| true, &|_| true);
    words
        .iter()
        .position(|w| w == "--color-scheme")
        .map_or_else(Vec::new, |at| words[at..at + 2].to_vec())
}

#[test]
fn a_stored_scheme_is_handed_over_and_a_reset_one_is_not() {
    let program = Scope::Program(ProgramName::new("tasks").expect("program"));
    let key = StarterSettings::key(SCHEME).expect("key");
    for scope in [Scope::General, program] {
        let store = MemoryStore::default();
        let dark = Raw::Str("dark".to_owned());
        store
            .write(&scope, Place::Profile, 0, &key, Some(&dark))
            .expect("written");
        assert_eq!(
            scheme_words(&store),
            ["--color-scheme", "dark"],
            "{scope:?}"
        );
        store
            .write(&scope, Place::Profile, 0, &key, None)
            .expect("reset");
        assert_eq!(scheme_words(&store), Vec::<String>::new(), "{scope:?}");
    }
}
