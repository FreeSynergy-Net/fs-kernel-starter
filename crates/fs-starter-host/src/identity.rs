//! Which program a description IS: the folder name of the system place, never the field `[program] name` alone. The identity is
//! what takes the window place, opens the settings, writes the run mark and introduces itself to the module services. Only
//! [`Identity::Installed`] can carry a right (`sources/settings_writers.rs`).
//!
//! Pattern: Specification (one description and the system places in, its identity out; the one place that decides it).

use std::path::Path;

use fs_settings::ProgramName;
use fs_starter::SystemPlaces;

/// The line for a description that names an installed program but is not it.
pub(crate) const NOT_INSTALLED: &str = "description-not-installed";
/// The code of a system program folder whose file names another program.
pub(crate) const NAME_DIFFERS: &str = "program-name-differs";

/// What a description whose file says `field` may call itself.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Identity {
    /// This program, by its checked folder in the system programs folder.
    Installed(String),
    /// A name nobody has installed (a developer's folder): its own window only, never a right.
    Local(String),
    /// None: it names an installed program and is not its checked system folder.
    Borrowed(String),
    /// None: the field is no program name.
    Nameless,
}

impl Identity {
    /// The name the window runs under; `None`: it runs without one (and `said` has the line).
    pub(crate) fn name(self) -> Option<String> {
        match self {
            Self::Installed(name) | Self::Local(name) => Some(name),
            Self::Borrowed(name) => {
                eprintln!("{}", borrowed_line(&name));
                None
            }
            Self::Nameless => {
                eprintln!("fs-starter: {NOT_INSTALLED}: the description names no program");
                None
            }
        }
    }
}

/// The identity of the package folder `path` whose `scaffold.toml` names `field`.
///
/// # Errors
/// [`NAME_DIFFERS`] with both names: `path` is a program folder of the system place and the file names another program.
pub(crate) fn of(path: &Path, field: &str, places: &SystemPlaces) -> Result<Identity, String> {
    let folder = places
        .programs()
        .filter(|programs| path.parent() == Some(programs.as_path()))
        .and_then(|_| path.file_name()?.to_str());
    if let Some(name) = folder {
        if name != field {
            return Err(format!(
                "{NAME_DIFFERS}: the folder is {name:?}, its scaffold.toml names {field:?}"
            ));
        }
        // the system folder itself, and only if it passes the system check
        if places.program_dir(name).is_ok() {
            return Ok(Identity::Installed(name.to_owned()));
        }
    }
    // the short name FIRST (card S1): `fs-settings` and `settings` are one program
    let Ok(short) = ProgramName::new(field) else {
        return Ok(Identity::Nameless);
    };
    if places.has_program(short.as_str()) || places.has_program(field) {
        Ok(Identity::Borrowed(short.as_str().to_owned()))
    } else {
        Ok(Identity::Local(field.to_owned()))
    }
}

/// The line that says a [`Identity::Borrowed`] name.
fn borrowed_line(name: &str) -> String {
    format!("fs-starter: {NOT_INSTALLED}: runs without the identity of {name}")
}

#[cfg(all(test, unix))]
#[path = "identity_tests.rs"]
mod tests;
