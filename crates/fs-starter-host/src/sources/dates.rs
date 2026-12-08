//! The date data of the host (K-W3): the port `Sources::dates` of `fs-forms-run` hands out the packages below `SHARE_DIR`
//! (`<root>/dates/<tag>/names.blob`, packed by `packaging/prepare-dates.sh`), so the calendar head draws "Montag" and "November 2026".
//!
//! Pattern: Dependency Injection at the port (`Sources::dates`), Adapter over `DateDir` of fs-components-mf2. The host formats nothing:
//! it only says where the packages are. When no package of the language of the session is there, the names stay neutral (the
//! fallback of `date_names`) and the host says so in ONE visible line per process run, never silently.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_components_mf2::{DateData, DateDir, NoDates};
use fs_components_words::Locale;
use fs_starter::SystemPlaces;

use super::starter::StarterSources;

/// Where the packages of the system level are: the shared folder of `places` (Unix: `SHARE_DIR`); Windows has no such folder (its
/// package brings no names).
fn share_root(places: &SystemPlaces) -> Option<PathBuf> {
    if cfg!(unix) {
        places.programs()?.parent().map(Path::to_path_buf)
    } else {
        None
    }
}

/// Where the date packages are, and the flag "the line was said" of one host run (cloned sources share it).
#[derive(Clone, Debug)]
pub struct Place {
    root: Option<PathBuf>,
    said: Arc<AtomicBool>,
}

impl Place {
    /// The packages of the system level of `places`.
    pub(super) fn of(places: &SystemPlaces) -> Self {
        Self {
            root: share_root(places),
            said: Arc::default(),
        }
    }
}

/// Whether a package of the language (the chain `de-AT`, `de`) is below `root`.
fn has_package(root: &Path, locale: &Locale) -> bool {
    locale
        .as_str()
        .split("-u-")
        .next()
        .and_then(|b| Locale::parse(b).ok())
        .unwrap_or_else(|| locale.clone())
        .chain()
        .iter()
        .any(|tag| {
            root.join("dates")
                .join(tag.as_str())
                .join("names.blob")
                .is_file()
        })
}

impl StarterSources {
    /// Another folder for the date packages (tests; the system level is `SHARE_DIR`).
    #[must_use]
    pub fn with_dates_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.dates.root = Some(root.into());
        self
    }

    /// The date data for a session in `locale`: the packages below the root; without a package for the language (or without a root)
    /// the neutral names, and ONE line to `say` (the first call only; the sources of one run share the flag).
    pub fn dates_for(&self, locale: &Locale, say: impl Fn(&str)) -> Arc<dyn DateData> {
        let Some(root) = &self.dates.root else {
            self.say_once(&say, || {
                "fs-starter: dates no package folder on this system; calendar names stay neutral"
                    .to_owned()
            });
            return Arc::new(NoDates);
        };
        if !has_package(root, locale) {
            self.say_once(&say, || {
                format!(
                    "fs-starter: dates package of {} missing ({}/dates/{}/names.blob); calendar names stay neutral",
                    locale.as_str(),
                    root.display(),
                    locale.primary()
                )
            });
        }
        Arc::new(DateDir::new(root))
    }

    /// The same date data without a word about missing packages: for the sentences of a module compiled into this program.
    pub(super) fn date_data(&self) -> Arc<dyn DateData> {
        match &self.dates.root {
            Some(root) => Arc::new(DateDir::new(root)),
            None => Arc::new(NoDates),
        }
    }

    fn say_once(&self, say: &impl Fn(&str), line: impl FnOnce() -> String) {
        if !self.dates.said.swap(true, Ordering::SeqCst) {
            say(&line());
        }
    }
}
