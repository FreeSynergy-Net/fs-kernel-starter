//! Which program a description IS: the folder name of the system place, never the field `[program] name` alone. The identity is
//! what takes the window place, opens the settings, writes the run mark and introduces itself to the module services.
//!
//! Pattern: Specification (one description and the system places in, its identity out; the one place that decides it).

use std::path::Path;

use fs_starter::SystemPlaces;

/// The line for a description that names an installed program but is not it.
pub(crate) const NOT_INSTALLED: &str = "description-not-installed";
/// The code of a system program folder whose file names another program.
pub(crate) const NAME_DIFFERS: &str = "program-name-differs";

/// What a description whose file says `field` may call itself.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Identity {
    /// This program: the system folder of that name, or a name nobody has installed.
    Program(String),
    /// None: it names an installed program and is not its checked system folder.
    Borrowed(String),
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
    match folder {
        Some(name) if name != field => Err(format!(
            "{NAME_DIFFERS}: the folder is {name:?}, its scaffold.toml names {field:?}"
        )),
        // the system folder itself, and only if it passes the system check
        Some(name) if places.program_dir(name).is_ok() => Ok(Identity::Program(name.to_owned())),
        _ if places.has_program(field) => Ok(Identity::Borrowed(field.to_owned())),
        _ => Ok(Identity::Program(field.to_owned())),
    }
}

/// The line that says a [`Identity::Borrowed`] name (a plain folder name, `has_program` took it).
pub(crate) fn borrowed_line(name: &str) -> String {
    format!("fs-starter: {NOT_INSTALLED}: runs without the identity of {name}")
}

#[cfg(all(test, unix))]
#[path = "identity_tests.rs"]
mod tests;
