//! Where the package file of each kind of owner lives: ONE file name, ONE installed root per [`OwnerKind`] (S2a, E0-1).
//! The collector (module `fs-module-setting`) and the packers ask here instead of each keeping its own table.
//!
//! Pattern: Value Object + Strategy ([`CatalogPlace`] asks the kind of the owner for the path; it reads and writes
//! nothing) and Specification ([`CatalogFile::owned_by`]: "this file declares only for this owner").
use crate::catalog_file::CatalogFile;
use crate::names::{Owner, OwnerKind};

/// The place of the package files of one [`OwnerKind`]: the same relative path in every package, the installed root
/// depends on the kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CatalogPlace(OwnerKind);

impl CatalogPlace {
    /// The relative path of the package file, the same in every package (source repo and installed): an EMPTY list
    /// (`setting = []`) is valid, the file is mandatory.
    pub const FILE: &'static str = "catalog/settings.toml";

    /// The place of `kind`.
    #[must_use]
    pub fn of(kind: OwnerKind) -> Self {
        Self(kind)
    }

    /// The kind this place is for.
    #[must_use]
    pub fn kind(self) -> OwnerKind {
        self.0
    }

    /// The installed root of the kind, without the owner's name. The data of the kind says it
    /// ([`crate::owner_kinds`]).
    #[must_use]
    pub fn root(self) -> &'static str {
        self.0.data().root_text()
    }

    /// The folder of the package of `owner`: the root alone where the kind has one folder for all (the scaffold),
    /// else `<root>/<name>`. The kind of `owner` is this place's kind; another owner has no folder here (`None`).
    #[must_use]
    pub fn folder(self, owner: &Owner) -> Option<String> {
        (owner.kind() == self.0).then(|| self.0.data().folder(owner.name()))
    }

    /// The installed package file of `owner` (`<folder>/catalog/settings.toml`); `None` for an owner of another kind.
    #[must_use]
    pub fn installed(self, owner: &Owner) -> Option<String> {
        self.folder(owner).map(|f| format!("{f}/{}", Self::FILE))
    }
}

impl CatalogFile {
    /// Whether every entry of the file names exactly `owner` (no package declares for another). An empty file is owned
    /// by anyone. The scaffold file names several areas (`fs.open`, `fs.rpc`), so it is checked per area, or by the
    /// kind of [`CatalogFile::owners`].
    #[must_use]
    pub fn owned_by(&self, owner: &Owner) -> bool {
        self.owners().iter().all(|o| o == owner)
    }
}
