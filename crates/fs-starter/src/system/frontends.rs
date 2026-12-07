//! The frontend places of an installed program: `<system>/frontends/<name>/`, next to `<system>/programs/<name>/`, where the
//! frontend packages put their layout files. The host reads them before the program folder, so each one passes the same check.
//!
//! Pattern: Specification (a folder is a frontend place only if it passes [`SystemPlaces::check`]) - deviation: it also names the
//! candidate folders.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::{SystemPlaces, SystemRefusal, plain_name};

impl SystemPlaces {
    /// The frontend places of the program whose data folder is `program_dir`, in the order they win. Empty when `program_dir` is
    /// not a folder of the system level (a description somewhere else is read as it is: an installed frontend never overrides
    /// it) or no frontend package put a folder there. The place, and its `forms/` folder if it has one, pass [`Self::check`].
    /// Only the system level: a folder of the user's own is not a system place and is not read.
    ///
    /// # Errors
    /// [`SystemRefusal::NotAbsolute`] when the folder name is not a plain name, else the refusal of [`Self::check`]. A place
    /// that is there and does not pass is refused, never left out silently.
    pub fn frontend_places(&self, program_dir: &Path) -> Result<Vec<PathBuf>, SystemRefusal> {
        // no system folder on this system: nothing is installed (an empty path must not match a bare word)
        let Some(system) = self.programs.parent() else {
            return Ok(Vec::new());
        };
        if program_dir.parent() != Some(self.programs.as_path()) {
            return Ok(Vec::new());
        }
        let name = program_dir
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|n| plain_name(n))
            .ok_or(SystemRefusal::NotAbsolute)?;
        let place = system.join("frontends").join(name);
        if !there(&place)? {
            return Ok(Vec::new());
        }
        self.check(&place)?;
        let forms = place.join("forms");
        if there(&forms)? {
            self.check(&forms)?;
        }
        Ok(vec![place])
    }
}

/// Whether something (a link too) is at `path`. Only "not found" is no.
fn there(path: &Path) -> Result<bool, SystemRefusal> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err(SystemRefusal::Unreadable),
    }
}
