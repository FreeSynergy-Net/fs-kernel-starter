//! The ONE link to a description on disk: the program folder together with its checked frontend places. `--check`,
//! `--check-system`, the window (also with `--sample-data`) and the settings window all ask here, so none of them reads another
//! file than the window shows. And the sentence for a person when the frontend of an installed program is not there.
//!
//! Pattern: Factory (builds the `FileLink` of a description; the check of the places is `SystemPlaces`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Args, Locale, TextId, Words};
use fs_forms_run::{Config, FileLink, HostError, View, session_locale};
use fs_starter::{Exit, SystemPlaces};

/// A description on disk and the frontend places that passed the check.
#[derive(Clone, Debug)]
pub(crate) struct Layouts {
    root: PathBuf,
    places: Vec<PathBuf>,
    /// The name of the installed program, when `root` is a folder of the system level.
    installed: Option<String>,
}

impl Layouts {
    /// The description at `root`.
    ///
    /// # Errors
    /// The coded line `frontend-place-refused` when a frontend place is there but does not pass the system check.
    pub(crate) fn of(root: &Path, system: &SystemPlaces) -> Result<Self, String> {
        let name = root.file_name().and_then(|n| n.to_str());
        let places = system.frontend_places(root).map_err(|why| {
            format!(
                "frontend-place-refused: {} ({why})",
                name.unwrap_or_default()
            )
        })?;
        // the same folder `--program` would take: only that one is told how to install a frontend
        let installed = name
            .filter(|n| system.program_dir(n).is_ok_and(|dir| dir == root))
            .map(str::to_owned);
        Ok(Self {
            root: root.to_path_buf(),
            places,
            installed,
        })
    }

    /// The link of the description the words of the window host name (`None`: no path, the socket answers).
    ///
    /// # Errors
    /// The exit code of a failure, after the line of [`Self::of`] was said.
    pub(crate) fn of_words(c: &Config, system: &SystemPlaces) -> Result<Option<Self>, ExitCode> {
        let layouts = c.description.as_deref().map(|p| Self::of(p, system));
        layouts.transpose().map_err(|line| {
            eprintln!("fs-starter: {line}");
            ExitCode::from(Exit::FAILED.code())
        })
    }

    /// The window shows only the code of a missing frontend: the sentence for a person goes to stderr before it.
    pub(crate) fn say_no_frontend(layouts: Option<&Self>, c: &Config) {
        if let Some(line) = layouts.and_then(|l| l.missing_line(&c.extends, &c.frontend)) {
            eprintln!("{line}");
        }
    }

    /// The link that reads the description, words in `lang`.
    pub(crate) fn link(&self, lang: impl Into<String>) -> FileLink {
        FileLink::new(&self.root, lang).with_frontend_places(self.places.clone())
    }

    /// The view of the frontend. With a frontend place the file that was read is said: it can be one of two.
    ///
    /// # Errors
    /// What `FileLink::load` answers.
    pub(crate) fn found(&self, extends: &str, frontend: &str) -> Result<View, HostError> {
        let loaded = self
            .link(session_locale().primary())
            .load(extends, frontend)?;
        if !self.places.is_empty() {
            eprintln!("fs-starter: {}", loaded.line());
        }
        Ok(loaded.view)
    }

    /// [`Self::no_frontend`] in the language of the session, for a caller that does not read the description itself.
    pub(crate) fn missing_line(&self, extends: &str, frontend: &str) -> Option<String> {
        let locale = session_locale();
        let error = self.link(locale.primary()).load(extends, frontend).err()?;
        self.no_frontend(&error, &locale)
    }

    /// The `AppStream` id of the program the layout of `frontend` is for (what `OpenWith` calls the program of the window).
    pub(crate) fn program_ref(
        &self,
        extends: &str,
        frontend: &str,
    ) -> Option<fs_forms_run::ProgramRef> {
        let loaded = self
            .link(session_locale().primary())
            .load(extends, frontend)
            .ok()?;
        fs_forms_run::ProgramRef::parse(&loaded.layout.doc().key.extends).ok()
    }

    /// The frontend places, for the window host (`run_code_in`).
    pub(crate) fn places(&self) -> &[PathBuf] {
        &self.places
    }

    /// The sentence for a person, with the next step, when `error` says that the frontend of this installed program is not
    /// there. The coded answer is said by the caller as before; this comes on top of it.
    pub(crate) fn no_frontend(&self, error: &HostError, locale: &Locale) -> Option<String> {
        let missing = match error {
            HostError::DescriptionMissing { .. } | HostError::LayoutMissing { .. } => true,
            HostError::FrontendUnknown { available, .. } => available.is_empty(),
            _ => false,
        };
        self.installed
            .as_deref()
            .filter(|_| missing)
            .map(|program| sentence(program, locale))
    }
}

/// The id of the sentence: the next step differs where there is no package manager (one place, no chain over systems).
const NO_FRONTEND: &str = if cfg!(windows) {
    "starter-no-frontend-windows"
} else {
    "starter-no-frontend"
};

fn sentence(program: &str, locale: &Locale) -> String {
    let sources = [
        Source {
            language: "en",
            text: fs_starter::TEXT_EN,
        },
        Source {
            language: "de",
            text: fs_starter::TEXT_DE,
        },
    ];
    let said = Mf2Texts::new(&sources, locale).say(
        &TextId::new(NO_FRONTEND),
        &Args::new().text("program", program),
    );
    // the command in the sentence is copied by hand: no invisible direction marks inside it
    said.text()
        .chars()
        .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
        .collect()
}

#[cfg(all(test, unix))]
#[path = "layouts_tests.rs"]
mod tests;
