//! Which program a description IS: the folder name of the system place, never the field `[program] name` alone. The identity is
//! what takes the window place, opens the settings, writes the run mark and introduces itself to the module services. Only
//! [`Identity::Installed`] can carry a right (`sources/settings_writers.rs`).
//!
//! Pattern: Specification (one description and the system places in, its identity out; the one place that decides it). Deviation: an
//! identity also says what it ATTESTS ([`Identity::attested`], Tell don't ask): the one thing the starter proves about the window.
//! The caller never matches on the kind of identity; [`Identity::installed`] is the one place that does.

use std::path::Path;

use fs_interfaces::module::ProgramName as AttestedProgram;
use fs_rpc::Attested;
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
    /// The checked folder name when this IS the installed program, else `None`: the one place that tells the kinds apart. A local
    /// name, a borrowed one and no name carry no proof (and so no right).
    pub(crate) fn installed(&self) -> Option<&str> {
        match self {
            Self::Installed(folder) => Some(folder),
            Self::Local(_) | Self::Borrowed(_) | Self::Nameless => None,
        }
    }

    /// What the starter attests about the WINDOW of this identity (Q3): `Attested::Program` for the installed program, nothing for
    /// every other kind. Never a module attestation: the module seat of a read link is stamped inside fs-rpc (`neighbour_seat`).
    // Link mode has no way yet to hand it to fs-rpc (`Composition` takes no attestation for the window; card `window-attested` at
    // fs-kernel-rpc). `expect` ends this line by itself as soon as the hand-over calls it.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "waits for the fs-rpc hook that takes the window's attestation"
        )
    )]
    pub(crate) fn attested(&self) -> Option<Attested> {
        self.installed()
            .and_then(|folder| AttestedProgram::of_installed(folder).ok())
            .map(Attested::Program)
    }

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
