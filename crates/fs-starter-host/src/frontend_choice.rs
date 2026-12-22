//! Which frontend of a program opens when the words name none: the person's stored choice (through the aliases of the package), else
//! the standard one (the first `[[frontend]]` of the package). A stored id that the package does not know is never opened: the standard
//! frontend opens and one coded line says so. Nothing in here picks a word of the command line: that one is decided before (`host.rs`).
//!
//! Pattern: Strategy (the order word > stored choice > standard is one object; the stored choice comes from a `Preference`).

use fs_starter::{FrontendId, Preference, ProgramName, StarterCode, keys};
use fs_kernel_types::coded::Coded;

use crate::package::Package;

/// The settled frontend of a start without a word: an id of the package (never a stored text), and the line to say when the stored
/// choice could not be followed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settled {
    /// The id that opens.
    pub id: String,
    /// The coded line (stderr) when the stored choice is not a frontend of the package.
    pub notice: Option<String>,
}

/// The decision of one package.
#[derive(Clone, Copy, Debug)]
pub struct FrontendChoice<'a> {
    package: &'a Package,
}

impl<'a> FrontendChoice<'a> {
    /// The decision for `package`.
    #[must_use]
    pub fn of(package: &'a Package) -> Self {
        Self { package }
    }

    /// The ids of the package, in the order of its file (the first is the standard one).
    #[must_use]
    pub fn known(self) -> Vec<String> {
        self.package
            .frontends
            .iter()
            .map(|f| f.id.clone())
            .collect()
    }

    /// The ids a stored value may hold: the frontends of the package, then the old ids its aliases name. A value outside this list would be
    /// refused by the settings as no choice of the list, so an alias could never be followed.
    #[must_use]
    pub fn readable(self) -> Vec<String> {
        let mut all = self.known();
        let olds = self.package.aliases.olds().filter(|old| !self.knows(old));
        all.extend(olds.map(str::to_owned));
        all
    }

    fn knows(self, id: &str) -> bool {
        self.package.frontends.iter().any(|f| f.id == id)
    }

    /// The frontend that opens when no word names one; `None` when the package names no frontend at all (`forms/*.toml` is searched).
    #[must_use]
    pub fn settle(self, preference: &dyn Preference) -> Option<Settled> {
        let standard = self.package.frontends.first()?.id.clone();
        let stored = ProgramName::parse(&self.package.program)
            .and_then(|program| preference.frontend(&program));
        let Some(stored) = stored else {
            return Some(Settled {
                id: standard,
                notice: None,
            });
        };
        match self.resolve(&stored) {
            Some(id) => Some(Settled { id, notice: None }),
            None => Some(Settled {
                notice: Some(Self::said(&stored, &standard)),
                id: standard,
            }),
        }
    }

    /// The id of the package that `stored` means: itself, or the one an alias row names. Only an id of the package comes out.
    fn resolve(self, stored: &FrontendId) -> Option<String> {
        let id = stored.as_str();
        if self.knows(id) {
            return Some(id.to_owned());
        }
        self.package
            .aliases
            .current(id)
            .filter(|current| self.knows(current))
            .map(str::to_owned)
    }

    fn said(stored: &FrontendId, standard: &str) -> String {
        let code = Coded::new(StarterCode::FrontendChoiceUnknown)
            .with_text(keys::FRONTEND, stored.as_str())
            .with_text(keys::FALLBACK, standard);
        format!("fs-starter: yellow {}", code.erase())
    }
}

#[cfg(test)]
#[path = "frontend_choice_tests.rs"]
mod tests;
