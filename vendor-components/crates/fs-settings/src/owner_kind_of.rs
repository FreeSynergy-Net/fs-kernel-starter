//! A kind of owner as an object in a registry: the shipped kinds are data (`catalog/owner-kinds.toml`), and
//! [`crate::OwnerKind`] is the name of one of them.
//!
//! Pattern: Strategy in a Registry.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use fs_kernel_registry::{Keyed, Registry};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use serde::Deserialize;

use crate::names::word_ok;

/// The shipped kinds. Compiled in: what an installed thing may declare is not changed by a file on the machine.
const DATA: &str = include_str!("../catalog/owner-kinds.toml");

/// Pattern: Value Object – the first part of every key of one kind of owner (`fs`, `module`, `program`): one lower-case
/// word.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyPrefix(String);

impl CheckedName for KeyPrefix {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            Err(TypeProblem::Empty)
        } else if word_ok(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(TypeProblem::Character)
        }
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for KeyPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object – the installed root of the packages of one kind of owner: an absolute path.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InstalledRoot(PathBuf);

impl InstalledRoot {
    /// The root `path`. It must start at the root of the file system (`has_root`, so that the same data reads on
    /// Windows, where `/usr` has a root but no drive).
    ///
    /// # Errors
    /// `path` is not absolute.
    pub fn parse(path: &Path) -> Result<Self, TypeProblem> {
        if path.has_root() {
            Ok(Self(path.to_owned()))
        } else {
            Err(TypeProblem::NotAbsolute)
        }
    }

    /// The path, for the outer edge.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

/// Pattern: Strategy in a Registry – a kind of owner (framework, module, program, theme, frontend, motion, sound …):
/// its key prefix and its installed root are shipped DATA; a new kind = a new entry. Replaces the `OwnerKind` matches.
pub trait OwnerKindOf: Keyed + Send + Sync {
    /// The first part of every key of this kind.
    fn prefix(&self) -> &KeyPrefix;

    /// Where the packages of this kind are installed.
    fn root(&self) -> &InstalledRoot;
}

/// Pattern: Value Object – a kind of owner as shipped data.
#[derive(Debug)]
pub struct ShippedOwnerKind {
    key: String,
    prefix: KeyPrefix,
    root: InstalledRoot,
    /// Its place in the data file: the order in which kinds sort.
    rank: usize,
    /// All owners of the kind share the root.
    one_folder: bool,
}

impl ShippedOwnerKind {
    pub(crate) fn rank(&self) -> usize {
        self.rank
    }

    /// The folder of the package of the owner `name`.
    pub(crate) fn folder(&self, name: &str) -> String {
        let root = self.root_text();
        if self.one_folder {
            root.to_owned()
        } else {
            format!("{root}/{name}")
        }
    }

    /// The root as text: it was read from text, so it always is one.
    pub(crate) fn root_text(&self) -> &str {
        self.root.as_path().to_str().unwrap_or_default()
    }
}

impl Keyed for ShippedOwnerKind {
    fn key(&self) -> &str {
        &self.key
    }
}

impl OwnerKindOf for ShippedOwnerKind {
    fn prefix(&self) -> &KeyPrefix {
        &self.prefix
    }

    fn root(&self) -> &InstalledRoot {
        &self.root
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    kind: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct Entry {
    key: String,
    prefix: String,
    root: String,
    #[serde(default)]
    one_folder: bool,
}

/// The kinds of `data`; `None` when anything is wrong: a bad word or root, a key or a prefix named twice.
fn read(data: &str) -> Option<Registry<ShippedOwnerKind>> {
    let file: File = toml::from_str(data).ok()?;
    let mut kinds = Registry::<ShippedOwnerKind>::new();
    for (rank, e) in file.kind.into_iter().enumerate() {
        let prefix = KeyPrefix::parse(&e.prefix).ok()?;
        if kinds.iter().any(|k| k.prefix == prefix) {
            return None;
        }
        kinds
            .register(Box::new(ShippedOwnerKind {
                key: e.key,
                prefix,
                root: InstalledRoot::parse(Path::new(&e.root)).ok()?,
                rank,
                one_folder: e.one_folder,
            }))
            .ok()?;
    }
    Some(kinds)
}

/// The shipped kinds of owners, by key.
///
/// # Panics
/// When the compiled-in data file is broken; a test reads it, so no build that passed can do this.
#[must_use]
pub fn owner_kinds() -> &'static Registry<ShippedOwnerKind> {
    static KINDS: OnceLock<Registry<ShippedOwnerKind>> = OnceLock::new();
    KINDS.get_or_init(|| read(DATA).expect("catalog/owner-kinds.toml is broken"))
}

#[cfg(test)]
mod tests;
