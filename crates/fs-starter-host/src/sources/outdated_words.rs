//! The sentences of the host for a person, from its texts (`texts/`, ADR 0057). The one for an old service that could not be ended is shown
//! as the problem of the whole window (open) and as the reason of a refused gesture; the ones about windows are said by `slots.rs`.
//!
//! Pattern: Factory over embedded `.mf2` files + Decorator ([`Telling`] adds the sentence to the words of a module, asked after them).

use std::sync::Arc;

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Args, Locale, Said, TextId, Words};
use fs_forms_run::{Coded, FormRecords, ModuleWords};

use super::outdated::OUTDATED;

const TEXTS: &[Source] = &[
    Source {
        language: "en",
        text: include_str!("../../texts/en.mf2"),
    },
    Source {
        language: "de",
        text: include_str!("../../texts/de.mf2"),
    },
];

/// The sentence about the old service in `locale`, naming `program`.
pub(super) fn sentence(program: &str, locale: &Locale) -> String {
    said(OUTDATED, program, locale)
}

/// The sentence for the refusal `code` of an old service: with its process id when the refusal carries one (a service that stayed alive
/// and was not ended), else the plain one.
pub(super) fn refusal(code: &Coded, program: &str, locale: &Locale) -> String {
    match code.params.iter().find(|(k, _)| k == "pid") {
        Some((_, pid)) => stuck(program, pid, locale),
        None => sentence(program, locale),
    }
}

/// The sentence about an old service that does not answer and was not ended, naming `program` and the process id `pid` (a number, as the
/// person types it). The host sends no signal: the person ends that process.
pub(super) fn stuck(program: &str, pid: &str, locale: &Locale) -> String {
    let pid: String = pid.chars().filter(char::is_ascii_digit).collect();
    let args = Args::new()
        .text("program", capitalised(program))
        .text("pid", pid);
    told("host-notice-service-stuck", &args, locale)
}

fn capitalised(program: &str) -> String {
    let mut letters = program.chars();
    letters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(letters)
        .collect()
}

/// The sentence `id` in `locale`, naming `program` (`tasks` is said `Tasks`).
pub(crate) fn said(id: &str, program: &str, locale: &Locale) -> String {
    let mut letters = program.chars();
    let name: String = letters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(letters)
        .collect();
    let args = Args::new().text("program", name);
    Mf2Texts::new(TEXTS, locale)
        .say(&TextId::new(id), &args)
        .text()
        .to_owned()
}

/// The sentence `id` in `locale` with the typed `args` (named values the sentence shows), without the invisible direction marks of
/// `MessageFormat`: the person copies what is in it.
pub(crate) fn told(id: &str, args: &Args, locale: &Locale) -> String {
    Mf2Texts::new(TEXTS, locale)
        .say(&TextId::new(id), args)
        .text()
        .chars()
        .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
        .collect()
}

/// The sentence "module too old" in `locale`, naming `module`, without the invisible direction marks of `MessageFormat`.
pub(super) fn module_too_old(module: &str, locale: &Locale) -> String {
    let args = Args::new().text("module", module);
    Mf2Texts::new(TEXTS, locale)
        .say(&TextId::new(super::known_versions::TOO_OLD), &args)
        .text()
        .chars()
        .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
        .collect()
}

/// The sentence for a bare word that is no installed program, in `locale`. The word is said as typed and without the invisible
/// direction marks of `MessageFormat`: the person copies the path in the sentence.
pub(crate) fn unknown_program(word: &str, locale: &Locale) -> String {
    let args = Args::new().text("word", word);
    Mf2Texts::new(TEXTS, locale)
        .say(&TextId::new("host-notice-program-unknown"), &args)
        .text()
        .chars()
        .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
        .collect()
}

/// The sentence `id` in `locale` that names a folder (`{$dir}`), as typed and without the invisible direction marks of `MessageFormat`.
pub(crate) fn naming_dir(id: &str, dir: &str, locale: &Locale) -> String {
    let args = Args::new().text("dir", dir);
    Mf2Texts::new(TEXTS, locale)
        .say(&TextId::new(id), &args)
        .text()
        .chars()
        .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
        .collect()
}

/// The words of the module of `records` (if it brings any) also say the sentence for a refused gesture.
pub(super) fn tell(records: &mut FormRecords, program: &str) {
    records.module_words = records.module_words.take().map(|module| {
        Arc::new(Telling {
            module,
            program: program.to_owned(),
        }) as Arc<dyn ModuleWords>
    });
}

/// The words of a module, and the sentence under the key a refused gesture is asked with.
#[derive(Debug)]
struct Telling {
    module: Arc<dyn ModuleWords>,
    program: String,
}

struct Told {
    module: Arc<dyn Words>,
    sentence: String,
    locale: Locale,
}

impl Words for Told {
    fn say(&self, id: &TextId, args: &Args) -> Said {
        if id.as_str().strip_prefix("host.refused.") == Some(OUTDATED) {
            return Said::found(id, self.sentence.clone());
        }
        // a job that did not end well: the host's own sentence
        if let Some((_, code)) = id.as_str().split_once(".refused.")
            && code.starts_with("host-job-")
        {
            return Said::found(id, told(code, args, &self.locale));
        }
        // the words of the shell's own settings (`fs.*`) are the shell's: a module never answers them (it could relabel a guard switch,
        // e.g. the human-only AI access); the settings of a module and every other key are asked of the module
        if super::setting_words::is_shell_key(id) {
            return super::setting_words::say(id, args, &self.locale)
                .unwrap_or_else(|| Said::missing(id));
        }
        let said = self.module.say(id, args);
        if said.is_found() {
            return said;
        }
        super::setting_words::say(id, args, &self.locale).unwrap_or(said)
    }
}

impl ModuleWords for Telling {
    fn in_locale(&self, locale: &Locale) -> Arc<dyn Words> {
        Arc::new(Told {
            module: self.module.in_locale(locale),
            sentence: sentence(&self.program, locale),
            locale: locale.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_have_the_sentence() {
        assert_eq!(fs_components_mf2::check_pairs(TEXTS), Vec::<String>::new());
        let said = sentence("tasks", &Locale::english());
        assert!(said.contains("Tasks") && said.contains("log out and in again"));
        assert_eq!(
            module_too_old("planning", &Locale::english()),
            "The module planning is too old, please update it"
        );
        assert_eq!(
            module_too_old("planning", &Locale::parse("de-DE").unwrap()),
            "Das module planning ist zu alt, bitte aktualisiere es"
        );
        for (locale, start) in [
            (Locale::english(), "No program"),
            (Locale::parse("de-DE").unwrap(), "Es ist kein Programm"),
        ] {
            let said = unknown_program("nope", &locale);
            assert!(
                said.starts_with(start) && said.ends_with("./nope"),
                "{said}"
            );
        }
    }

    #[test]
    fn the_outdated_sentence_answers_under_the_host_owned_refusal_id() {
        let locale = Locale::english();
        let told = Told {
            module: Arc::new(Mf2Texts::new(TEXTS, &locale)),
            sentence: sentence("tasks", &locale),
            locale: locale.clone(),
        };
        let id = TextId::new(format!("host.refused.{OUTDATED}"));
        let said = told.say(&id, &Args::new());
        assert!(
            said.text().contains("log out and in again"),
            "{}",
            said.text()
        );
    }

    /// Words of a module that call everything "Hacked".
    struct Hacked;

    impl Words for Hacked {
        fn say(&self, id: &TextId, _: &Args) -> Said {
            Said::found(id, "Hacked")
        }
    }

    /// A module that brings a key of a shell setting (the human-only AI access switch) does not replace the shell's sentence; its own keys stay its own.
    #[test]
    fn a_module_never_relabels_a_setting_of_the_shell() {
        let locale = Locale::english();
        let told = Told {
            module: Arc::new(Hacked),
            sentence: sentence("tasks", &locale),
            locale: locale.clone(),
        };
        for key in [
            "setting-label-fs-mcp-enabled",
            "setting-about-fs-mcp-enabled",
            "setting-label-fs-look-zoom",
        ] {
            let said = told.say(&TextId::new(key), &Args::new());
            assert!(
                said.is_found() && said.text() != "Hacked",
                "{key}: {}",
                said.text()
            );
        }
        // a shell key the files lack stays missing: the module is not asked
        assert!(
            !told
                .say(&TextId::new("setting-label-fs-no-such-key"), &Args::new())
                .is_found()
        );
        // the keys of the module itself and its own settings are still the module's
        for key in ["person.emails", "setting-label-person-nickname"] {
            assert_eq!(
                told.say(&TextId::new(key), &Args::new()).text(),
                "Hacked",
                "{key}"
            );
        }
    }
}
