//! Where the files of a packed texts package come from: a directory, or bytes compiled into the program.
//!
//! Pattern: Strategy — `PackageFiles` only lists and hands out files; which files a language takes and how they are checked
//! is the one loader in `packed.rs`, so both sources have the same rules and the same errors. A further source (an archive,
//! a store) is a new object here; the loader stays untouched.

use std::path::{Path, PathBuf};

use crate::LoadError;

/// Strategy: the files of ONE texts package (`manifest.mf2m`, `<tag>.<hash>.mf2b`), by bare file name.
pub trait PackageFiles {
    /// The file names of the package, in any order.
    ///
    /// # Errors
    /// `LoadError::Read` when the package cannot be listed.
    fn names(&self) -> Result<Vec<String>, LoadError>;

    /// The content of the file `name`.
    ///
    /// # Errors
    /// `LoadError::Read` when the file is not there or cannot be read.
    fn read(&self, name: &str) -> Result<Vec<u8>, LoadError>;

    /// How an error message names the file `name`.
    fn label(&self, name: &str) -> String {
        name.to_owned()
    }
}

/// An installed package: the files of a directory.
#[derive(Clone, Debug)]
pub struct PackageDir {
    dir: PathBuf,
}

impl PackageDir {
    /// The package in `dir`.
    pub fn new(dir: impl AsRef<Path>) -> Self {
        Self {
            dir: dir.as_ref().to_path_buf(),
        }
    }
}

impl PackageFiles for PackageDir {
    fn names(&self) -> Result<Vec<String>, LoadError> {
        let list = std::fs::read_dir(&self.dir)
            .map_err(|e| LoadError::Read(format!("{}: {e}", self.dir.display())))?;
        // A name that is not UTF-8 is no file of the packer.
        Ok(list
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect())
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, LoadError> {
        std::fs::read(self.dir.join(name))
            .map_err(|e| LoadError::Read(format!("{}: {e}", self.label(name))))
    }

    fn label(&self, name: &str) -> String {
        self.dir.join(name).display().to_string()
    }
}

/// A package compiled into the program: `(file name, content)` pairs, typically with `include_bytes!`. The names are the
/// names the packer wrote (the language of a catalog is read from its name).
#[derive(Clone, Copy, Debug)]
pub struct PackedBytes<'a> {
    files: &'a [(&'a str, &'a [u8])],
}

impl<'a> PackedBytes<'a> {
    /// The package made of `files`.
    pub const fn new(files: &'a [(&'a str, &'a [u8])]) -> Self {
        Self { files }
    }
}

impl PackageFiles for PackedBytes<'_> {
    fn names(&self) -> Result<Vec<String>, LoadError> {
        Ok(self.files.iter().map(|(n, _)| (*n).to_owned()).collect())
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, LoadError> {
        self.files
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, bytes)| bytes.to_vec())
            .ok_or_else(|| LoadError::Read(format!("{name}: not in the package")))
    }
}
