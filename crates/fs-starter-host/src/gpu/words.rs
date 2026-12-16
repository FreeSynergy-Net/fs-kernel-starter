//! The sentences for a graphics problem, in the person's language (`texts/*.mf2`): they tell what the window needs and what was found.
//!
//! Pattern: Facade over the host's text catalog (the word id is a const, the sentence lives in the texts; the values it shows are typed
//! arguments of the text object: `wants` from the data of the system, `found` from the adapters of the preflight, `env` from the data).

use fs_components_words::{Args, Locale};

use super::report::Report;
use super::rules::rules;
use crate::sources::outdated_words::{said, told};

/// The word id of the sentence after a graphics failure of the window (en and de in `texts/`).
pub(super) const GRAPHICS_FAILED: &str = "host-gpu-failed";

/// The word id of the sentence said when the window was not opened (en and de in `texts/`).
pub(super) const WINDOW_NOT_OPENED: &str = "host-gpu-not-opened";

/// The word id of "nothing" for the list of what was found.
const FOUND_NOTHING: &str = "host-gpu-found-nothing";

/// "The window could not use the graphics of this system. It needs ..., this system has ...", for the lines below.
pub(super) fn graphics_failed(report: &Report) -> String {
    sentence(GRAPHICS_FAILED, report, &fs_forms_run::session_locale())
}

/// "The window was not opened. It needs ..., this system has ...", with the way to try anyway.
pub(super) fn window_not_opened(report: &Report) -> String {
    sentence(WINDOW_NOT_OPENED, report, &fs_forms_run::session_locale())
}

fn sentence(id: &str, report: &Report, locale: &Locale) -> String {
    let found = report.found();
    let found = if found.is_empty() {
        said(FOUND_NOTHING, "", locale)
    } else {
        found.join(", ")
    };
    let wants = rules().wants(report.os(), locale.primary());
    let args = Args::new()
        .text("wants", wants)
        .text("found", found)
        .text("env", rules().force_env());
    told(id, &args, locale)
}
