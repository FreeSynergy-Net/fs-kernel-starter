//! The sentences for a graphics problem, in the person's language (`texts/*.mf2`): they tell what the window needs and what was found.
//!
//! Pattern: Facade over the host's text catalog (the word id is a const, the sentence lives in the texts; the values it shows are typed
//! arguments of the text object: `wants` from the data of the system, `found` from the adapters of the preflight, `env` from the data).

use fs_components_words::{Args, Locale};

use super::report::Report;
use super::rules::{WANTS_UNKNOWN, rules};
use super::texts::{said, told};

/// The word id of the sentence after a graphics failure of the window (en and de in `texts/`).
pub(super) const GRAPHICS_FAILED: &str = "host-gpu-failed";

/// The word id of the headline of the notice after a graphics failure.
pub(super) const GRAPHICS_FAILED_TITLE: &str = "host-gpu-failed-title";

/// The word id of the sentence said when the window was not opened (en and de in `texts/`).
pub(super) const WINDOW_NOT_OPENED: &str = "host-gpu-not-opened";

/// The word id of the headline of the notice when the window was not opened.
pub(super) const WINDOW_NOT_OPENED_TITLE: &str = "host-gpu-not-opened-title";

/// The word id of "nothing" for the list of what was found.
const FOUND_NOTHING: &str = "host-gpu-found-nothing";

/// "The window could not use the graphics of this system. It needs ..., this system has ...", for the lines below.
pub(super) fn graphics_failed(report: &Report, locale: &Locale) -> String {
    sentence(GRAPHICS_FAILED, report, Lines::Above, locale)
}

/// The sentence after a graphics failure of the running window, for the screen.
pub(super) fn graphics_failed_notice(report: &Report, locale: &Locale) -> Refusal {
    Refusal {
        title: said(GRAPHICS_FAILED_TITLE, locale),
        beside_lines: sentence(GRAPHICS_FAILED, report, Lines::Above, locale),
        alone: sentence(GRAPHICS_FAILED, report, Lines::Absent, locale),
    }
}

/// "The window was not opened. It needs ..., this system has ...", with the way to try anyway: for the terminal and for the screen.
pub(super) fn window_not_opened(report: &Report, locale: &Locale) -> Refusal {
    notice(report, locale)
}

/// The sentence for a refused window, worded from the text objects (the host shows it by its own ways).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The headline of a box or a notification.
    pub title: String,
    /// The sentence where the `gpu:` lines stand above it (the terminal).
    pub beside_lines: String,
    /// The sentence where it stands alone (the screen).
    pub alone: String,
}

fn notice(report: &Report, locale: &Locale) -> Refusal {
    Refusal {
        title: said(WINDOW_NOT_OPENED_TITLE, locale),
        beside_lines: sentence(WINDOW_NOT_OPENED, report, Lines::Above, locale),
        alone: sentence(WINDOW_NOT_OPENED, report, Lines::Absent, locale),
    }
}

/// Whether the `gpu:` lines stand above the sentence: a variant inside the text object, the person on the screen sees no lines.
#[derive(Clone, Copy)]
enum Lines {
    Above,
    Absent,
}

impl Lines {
    fn word(self) -> &'static str {
        match self {
            Self::Above => "above",
            Self::Absent => "absent",
        }
    }
}

fn sentence(id: &str, report: &Report, lines: Lines, locale: &Locale) -> String {
    let found = report.found();
    let found = if found.is_empty() {
        said(FOUND_NOTHING, locale)
    } else {
        found.join(", ")
    };
    let wants = wants_text(rules().wants_id(report.os()), locale);
    let args = Args::new()
        .text("wants", wants)
        .text("found", found)
        .text("env", rules().force_env())
        .text("lines", lines.word());
    told(id, &args, locale)
}

/// What the window needs, as the text object `id` says it; a text that is missing says the fallback text object, never raw words.
fn wants_text(id: &str, locale: &Locale) -> String {
    let text = said(id, locale);
    if text.is_empty() || text == id {
        said(WANTS_UNKNOWN, locale)
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANGUAGES: [&str; 2] = ["en", "de"];

    fn locale(language: &str) -> Locale {
        Locale::parse(language).unwrap()
    }

    #[test]
    fn every_needs_row_names_a_text_that_exists_in_en_and_de() {
        for os in rules().systems() {
            let id = rules().wants_id(os);
            for language in LANGUAGES {
                let text = said(id, &locale(language));
                assert!(!text.is_empty() && text != id, "{os}/{language}: {id}");
            }
        }
        for language in LANGUAGES {
            let text = said(WANTS_UNKNOWN, &locale(language));
            assert!(!text.is_empty() && text != WANTS_UNKNOWN, "{language}");
        }
    }

    #[test]
    fn an_os_without_a_row_tells_the_fallback_text() {
        let en = wants_text(rules().wants_id("plan9"), &locale("en"));
        assert_eq!(en, said(WANTS_UNKNOWN, &locale("en")));
        assert_ne!(en, "");
    }

    #[test]
    fn a_missing_id_tells_the_fallback_text() {
        let en = wants_text("host-gpu-wants-nowhere", &locale("en"));
        assert_eq!(en, said(WANTS_UNKNOWN, &locale("en")));
    }

    #[test]
    fn the_wants_are_the_sentences_of_the_texts() {
        assert_eq!(
            wants_text("host-gpu-wants-windows", &locale("en")),
            "DirectX 12 or above"
        );
        assert_eq!(
            wants_text("host-gpu-wants-windows", &locale("de")),
            "DirectX 12 oder höher"
        );
    }

    #[test]
    fn the_notice_is_worded_in_en_and_de_and_speaks_of_lines_only_where_they_are() {
        // the lines are recognised by their prefix: "above" also stands in what Windows needs ("DirectX 12 or above")
        for language in LANGUAGES {
            let said = notice(&Report::empty(), &locale(language));
            assert!(!said.title.is_empty() && said.title != WINDOW_NOT_OPENED_TITLE);
            assert!(said.beside_lines.contains("gpu:"), "{}", said.beside_lines);
            assert!(!said.alone.contains("gpu:"), "{}", said.alone);
            for text in [&said.beside_lines, &said.alone] {
                assert!(text.contains("FS_STARTER_TRY_WINDOW"), "{text}");
                assert!(!text.contains('{'), "every placeholder is filled: {text}");
            }
        }
    }
}
