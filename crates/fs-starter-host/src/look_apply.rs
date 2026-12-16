//! The look of a start: asks the registered settings (only for a window of the program itself), decides with [`crate::look::resolve`], says the
//! lines on stderr and hands the words to the window host (`--style NAME`, and `--color-scheme` / `--icon-set` as soon as it knows them).
//!
//! Pattern: Adapter (the words of the start in, the words of the start out).

use fs_components_styles::StyleId;
use fs_settings::ProgramName;

use crate::look::{Wanted, hand_over, resolve, style_word};
use crate::look_registry::standard;
use crate::registered::SettingsStart;

/// The words with the decided look. `program` is `Some` only for a window of the program itself (a one-time `--picture` and sample data
/// read no settings: only the word counts there). `installed` are the frontend ids of the program's package.
pub(crate) fn apply(
    settings: &dyn SettingsStart,
    args: &[String],
    program: Option<&str>,
    installed: &[String],
) -> Vec<String> {
    let word = style_word(args);
    let registry = standard();
    let (wanted, unavailable) = match program.and_then(|p| ProgramName::new(p).ok()) {
        Some(name) => settings.wanted_among(word, &name, installed, &registry),
        None => (
            Wanted {
                word,
                ..Wanted::default()
            },
            None,
        ),
    };
    let look = resolve(&wanted, &registry);
    let (words, lines) = hand_over(
        args,
        &look,
        &|name| StyleId::from_name(name).is_some(),
        &|word| fs_forms_run::HELP.contains(word),
    );
    unavailable
        .iter()
        .chain(&look.notices)
        .chain(&lines)
        .for_each(|l| eprintln!("{l}"));
    eprintln!("{}", look.line());
    words
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use fs_components_styles::theme_registry::ThemeRegistry;

    use super::*;

    /// Settings that keep the offer list they were opened with.
    #[derive(Default)]
    struct Keeps(Mutex<Vec<String>>);

    impl SettingsStart for Keeps {
        fn open_line(&self, _: &str) -> Option<String> {
            None
        }
        fn wanted(
            &self,
            word: Option<String>,
            _: &ProgramName,
            _: &dyn ThemeRegistry,
        ) -> (Wanted, Option<String>) {
            (
                Wanted {
                    word,
                    ..Wanted::default()
                },
                None,
            )
        }
        fn wanted_among(
            &self,
            word: Option<String>,
            program: &ProgramName,
            installed: &[String],
            registry: &dyn ThemeRegistry,
        ) -> (Wanted, Option<String>) {
            installed.clone_into(&mut self.0.lock().expect("lock"));
            self.wanted(word, program, registry)
        }
    }

    #[test]
    fn the_look_is_read_from_settings_opened_with_the_frontends_of_the_program() {
        let settings = Keeps::default();
        let ids = ["calendar".to_owned(), "board".to_owned()];
        apply(&settings, &[], Some("calendars"), &ids);
        assert_eq!(*settings.0.lock().expect("lock"), ids);
    }
}
