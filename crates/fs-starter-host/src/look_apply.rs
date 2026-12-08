//! The look of a start: asks the registered settings (only for a window of the program itself), decides with [`crate::look::resolve`], says the
//! lines on stderr and hands the words to the window host (`--style NAME`, and `--color-scheme` / `--icon-set` when a setting names one; a word of the start wins over a setting).
//!
//! Pattern: Adapter (the words of the start in, the words of the start out).

use fs_components_styles::theme_registry::{ThemeKind, ThemeRegistry};
use fs_settings::ProgramName;

use crate::look::{Wanted, hand_over, resolve, style_word};
use crate::look_registry::standard;
use crate::registered::SettingsStart;

/// The words with the decided look. `program` is `Some` only for a window of the program itself (a one-time `--picture` and sample data
/// read no settings: only the word counts there).
pub(crate) fn apply(
    settings: &dyn SettingsStart,
    args: &[String],
    program: Option<&str>,
) -> Vec<String> {
    let word = style_word(args);
    let registry = standard();
    let (wanted, unavailable) = match program.and_then(|p| ProgramName::new(p).ok()) {
        Some(name) => settings.wanted(word, &name, &registry),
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
        &|name| registry.names(ThemeKind::Style).iter().any(|n| n == name),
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
