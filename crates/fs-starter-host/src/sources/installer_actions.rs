//! The port `ReferencedActions` of forms on the host: the commands the owner of a referred record allows (with the set the person is
//! shown and the revision of the SAME read as `expect`), and the host's own "Open" for an installed program.
//!
//! Pattern: Adapter (the host's mediator [`super::referenced`] as the forms port) + Command (one object per press).
//!
//! SECURITY: rights stay in the owner's door; a press sends only what that door offered, with the revision the person saw. The set
//! shown is checked to hold the record before anything is sent.

use std::sync::Arc;

use fs_components_words::{Locale, TextId};
use fs_forms_run::{
    Coded, Companion, Companions, Readable, ReferencedAction, ReferencedActions as PortActions,
    RequestAnswer, accepted, refused, session_locale,
};
use fs_kernel_interfaces::module::{RecordId, TargetType};
use fs_kernel_types::{BasicValue as _, Language, Line, Text};

use super::installed_program::{InstalledProgram, InstalledPrograms};
use super::job_follow::FAILED;
use super::outdated_words::told;
use super::referenced::{Action, Actions, ReferencedActions, Refusal};
use super::starter::{StarterSources, line};

/// The refusal of a set that is not the one shown (the module's and forms' word).
const SET_CHANGED: &str = "set-changed";
/// The languages the host's own words are in.
const HOST_LANGUAGES: [&str; 2] = ["en", "de"];

/// The host's actions on referred records.
#[derive(Clone, Debug)]
pub(super) struct HostActions {
    sources: StarterSources,
    programs: InstalledPrograms,
}

impl HostActions {
    pub(super) fn new(sources: StarterSources) -> Self {
        Self {
            sources,
            programs: InstalledPrograms::of_system(),
        }
    }

    /// The words of the module's command in the language of the session; the key itself where the module says none.
    fn label(&self, from: &Actions, action: &Action) -> Arc<dyn Readable> {
        let key = action.label().as_str();
        let locale = session_locale();
        let module = from.module().as_str();
        let words = self.sources.modules.find(module).and_then(|known| {
            let dates = fs_forms_run::Sources::dates(&self.sources);
            known.catalog().words(module, &dates)
        });
        let said = words.map(|w| {
            w.in_locale(&locale)
                .say(&TextId::new(key), &fs_components_words::Args::new())
        });
        let text = match said {
            Some(s) if s.is_found() => s.text().to_owned(),
            _ => key.to_owned(),
        };
        Arc::new(one_line([("en", text.clone()), ("de", text)]))
    }

    /// The command of the owner as a button: every press first asks (with what comes along, or that nothing else does); a removal
    /// (`access = delete`) brings no list.
    fn command(&self, from: &Actions, record: &RecordId, action: &Action) -> ReferencedAction {
        let label = self.label(from, action);
        let along = match from.found().along(record, action.removes()) {
            Ok(along) => along,
            Err(why) => {
                return ReferencedAction::disabled(label, Arc::new(host(why.text_id())));
            }
        };
        let companions = Companions::new(along.iter().map(|id| {
            let name: Arc<dyn Readable> = Arc::new(same_everywhere(id.as_str()));
            Companion::new(id.clone(), name)
        }));
        let (sources, from, chosen) = (self.sources.clone(), from.clone(), action.clone());
        let press = move |seen: &Companions| -> RequestAnswer {
            // exactly the set the person read, else nothing is sent
            if !seen.all().iter().map(Companion::record).eq(along.iter()) {
                return refused(SET_CHANGED);
            }
            match sources.send(&from, &chosen, &[]) {
                Ok(_) => accepted(),
                Err(code) => {
                    eprintln!("fs-starter: {}", line(&code));
                    refused(door_word(&code))
                }
            }
        };
        ReferencedAction::enabled(label, Arc::new(press)).bringing(companions)
    }
}

/// The word of the door's refusal forms has a sentence for: `set-changed` comes as the detail of a rejected command. Only this
/// one known word is taken from the door's text; anything else stays the code.
fn door_word(code: &Coded) -> &str {
    let changed = ["form-source-rejected", FAILED].contains(&code.code.as_str())
        && code
            .params
            .iter()
            .any(|(name, said)| name == "reason" && said == SET_CHANGED);
    if changed { SET_CHANGED } else { &code.code }
}

/// "Open": start the installed program.
fn open(program: InstalledProgram) -> ReferencedAction {
    let press = move |_: &Companions| -> RequestAnswer {
        match program.start() {
            Ok(()) => accepted(),
            Err(e) => {
                eprintln!("fs-starter: program-not-started {e}");
                refused("program-not-started")
            }
        }
    };
    ReferencedAction::enabled(Arc::new(host("common.open")), Arc::new(press))
}

/// A sentence of the host, in every language it is written in.
fn host(id: &str) -> Line {
    one_line(HOST_LANGUAGES.map(|tag| {
        let locale = Locale::parse(tag).unwrap_or_else(|_| Locale::english());
        (tag, told(id, &fs_components_words::Args::new(), &locale))
    }))
}

/// A text that is the same in every language (a package name, a module's finished sentence).
fn same_everywhere(text: &str) -> Line {
    one_line(HOST_LANGUAGES.map(|tag| (tag, text.to_owned())))
}

fn one_line<const N: usize>(all: [(&str, String); N]) -> Line {
    let mut out = Line::default();
    for (tag, text) in all {
        if let (Ok(language), Ok(text)) = (Language::parse(tag), Text::parse(&text)) {
            out.set(Some(language), text);
        }
    }
    out
}

impl PortActions for HostActions {
    fn actions(&self, of: &TargetType, record: &RecordId) -> Vec<ReferencedAction> {
        let from = match self.sources.look(of, record) {
            Ok(from) => from,
            Err(refusal) => {
                if let Refusal::Door(code) = &refusal {
                    eprintln!("fs-starter: {}", line(code));
                }
                return Vec::new();
            }
        };
        let mut all: Vec<ReferencedAction> = from
            .offered()
            .iter()
            .map(|a| self.command(&from, record, a))
            .collect();
        if let Some(why) = from.found().blocked() {
            all.push(ReferencedAction::disabled(
                Arc::new(host("common.install")),
                Arc::new(same_everywhere(why)),
            ));
        }
        if from.found().on_system()
            && let Some(program) = self.programs.of_package(record.as_str())
        {
            all.push(open(program));
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hosts_words_are_there_in_both_languages() {
        for id in [
            "common.open",
            "common.install",
            "host-action-set-unreadable",
            "host-action-set-unseen",
        ] {
            for tag in HOST_LANGUAGES {
                let locale = Locale::parse(tag).unwrap();
                let said = told(id, &fs_components_words::Args::new(), &locale);
                assert!(!said.is_empty() && said != id, "{tag} {id}: {said}");
            }
        }
    }
}
