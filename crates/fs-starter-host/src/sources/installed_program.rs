//! "Start the installed program of a package": the name of the package as a checked program name, the one place a program is looked
//! for is the system folder of programs, and it is started with no arguments. Nothing of data becomes a path or an argument.
//!
//! Pattern: Value Object ([`InstalledProgram`]) made by a Factory over the system folder ([`InstalledPrograms`]).

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fs_settings::ProgramName;

/// The prefix of the packages that are our programs, and of their commands.
const PREFIX: &str = "fs-";

/// Where installed programs are.
#[derive(Clone, Debug, Default)]
pub(super) struct InstalledPrograms {
    bin: Option<PathBuf>,
}

impl InstalledPrograms {
    /// The programs of the system (none where there is no system folder).
    #[must_use]
    pub(super) fn of_system() -> Self {
        Self {
            bin: crate::open_setting::system_bin().map(Path::to_path_buf),
        }
    }

    /// The program the package `package` installs, only when its command `fs-<name>` is a file in the system folder.
    #[must_use]
    pub(super) fn of_package(&self, package: &str) -> Option<InstalledProgram> {
        let name = ProgramName::new(package.strip_prefix(PREFIX)?).ok()?;
        let path = self
            .bin
            .as_ref()?
            .join(format!("{PREFIX}{}", name.as_str()));
        path.is_file().then_some(InstalledProgram { path })
    }
}

/// An installed program that can be started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InstalledProgram {
    path: PathBuf,
}

impl InstalledProgram {
    /// Start it, detached from this window; its end is collected on a thread of its own.
    ///
    /// # Errors
    /// What the system says when it cannot be started.
    pub(super) fn start(&self) -> io::Result<()> {
        let mut child = Command::new(&self.path).stdin(Stdio::null()).spawn()?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_checked_name_of_a_file_in_the_system_folder_is_a_program() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("fs-tasks"), "").unwrap();
        std::fs::create_dir(dir.path().join("fs-folder")).unwrap();
        let all = InstalledPrograms {
            bin: Some(dir.path().to_path_buf()),
        };
        assert!(all.of_package("fs-tasks").is_some());
        for no in [
            "tasks",
            "fs-absent",
            "fs-folder",
            "fs-",
            "fs-../fs-tasks",
            "fs-/bin/sh",
            "fs-tasks --x",
        ] {
            assert!(all.of_package(no).is_none(), "{no}");
        }
        assert!(
            InstalledPrograms::default()
                .of_package("fs-tasks")
                .is_none()
        );
    }
}
