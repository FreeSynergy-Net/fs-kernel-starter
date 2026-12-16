//! The name of an icon: what code, forms and manifests carry. The picture is in an icon set outside the code (`icon_lookup.rs`).
//!
//! Pattern: Value Object — parsed once at the edge, the check inside. Names of the freedesktop Icon Naming Specification
//! (ASCII letters, digits, `-`, `_`, `.`), plus `+` for the names of media types (`image-svg+xml`, shared-mime-info);
//! capitals are accepted for application ids (`net.freesynergy.Starter`). No separator of a path can be in a name.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::{Mutex, PoisonError};

/// How long a name may be, the limit of a catalog name.
const LONGEST: usize = 96;
/// How many different names read from data are kept (each once, for the life of the process).
const MOST_PARSED: usize = 4096;
/// The namespace of an icon in the catalog of names.
const CATALOG: &str = "icon.";

static PARSED: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// Why a text is no icon name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconNameProblem {
    /// Nothing is written.
    Empty,
    /// Longer than a name may be.
    TooLong,
    /// The name does not start with a letter or a digit.
    BadStart,
    /// A character no icon name has (a space, a slash, a colon, anything outside ASCII).
    BadCharacter,
    /// A catalog name without the namespace `icon.`.
    NotAnIcon,
    /// The data of this process has already named more different icons than are kept.
    TooMany,
}

const fn problem(name: &str) -> Option<IconNameProblem> {
    let bytes = name.as_bytes();
    if bytes.is_empty() {
        return Some(IconNameProblem::Empty);
    }
    if bytes.len() > LONGEST {
        return Some(IconNameProblem::TooLong);
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return Some(IconNameProblem::BadStart);
    }
    let mut at = 1;
    while at < bytes.len() {
        let c = bytes[at];
        if !(c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'+')) {
            return Some(IconNameProblem::BadCharacter);
        }
        at += 1;
    }
    None
}

/// The name of an icon (`document-save`). In the catalog of names it is written `icon.document-save` (its `Display`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IconName(&'static str);

impl IconName {
    /// The icon called `name`, for a name written in code; in a `const` a wrong one does not compile.
    ///
    /// # Panics
    /// When `name` is no icon name.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        assert!(problem(name).is_none(), "not an icon name");
        Self(name)
    }

    /// The icon name written in data (`document-save`).
    ///
    /// # Errors
    /// [`IconNameProblem`] when the text is no icon name.
    pub fn parse(written: &str) -> Result<Self, IconNameProblem> {
        if let Some(problem) = problem(written) {
            return Err(problem);
        }
        let mut kept = PARSED.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = kept.get(written) {
            return Ok(Self(known));
        }
        if kept.len() >= MOST_PARSED {
            return Err(IconNameProblem::TooMany);
        }
        let name: &'static str = Box::leak(written.into());
        kept.insert(name);
        Ok(Self(name))
    }

    /// The icon of a catalog name (`icon.document-save`).
    ///
    /// # Errors
    /// [`IconNameProblem`] when the namespace is not `icon.` or the rest is no icon name.
    pub fn from_catalog(written: &str) -> Result<Self, IconNameProblem> {
        written
            .strip_prefix(CATALOG)
            .ok_or(IconNameProblem::NotAnIcon)
            .and_then(Self::parse)
    }

    /// The next more general name, the fallback of the Icon Naming Specification: the part before the last `-`
    /// (`edit-copy-symbolic`, then `edit-copy`, then `edit`). A part of this name, so nothing new is kept and nothing can fail.
    #[must_use]
    pub fn shorter(self) -> Option<Self> {
        self.0.rsplit_once('-').map(|(stem, _)| Self(stem))
    }

    /// The name as the specification writes it: the outer edge, where a set looks for a file.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for IconName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{CATALOG}{}", self.0)
    }
}
