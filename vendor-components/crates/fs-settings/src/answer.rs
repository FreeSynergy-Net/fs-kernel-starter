//! The answer to the command `app.settings`: the gathered catalog as data ([`SettingsView`]).
//!
//! Pattern: Command Handler – the filtering is [`ScopedView::of`]; this handler answers the old shape over it, without a
//! ruling ([`Unasked`]); `answer(key)` is `answer_for(None, key)` (the one handler of `fs_components_commands::standard::SETTINGS` (the literal is checked against it in `fs-components-app`); the host calls it, the shell never draws).
//! The scaffold only DELIVERS: no widget, nothing shown, nothing stored. The form `settings` (Forms) draws the view; a
//! change goes through `fs-settings`, never through this type.
//!
//! The parameter `key` (optional, a declared setting or a group id):
//! - none: every group;
//! - the key of a declared setting: only that group, with only that entry;
//! - the id of a group: only that group;
//! - anything else: an EMPTY list, no error (the jump of a remembered answer may name a setting that is gone).

use crate::view::SettingsView;
use crate::{Catalog, CatalogFile, Coded, Owner, ScopedView, SettingCode, Unasked};

/// The id of the command this type answers.
pub const COMMAND: &str = "app.settings";

/// The handler of `app.settings`: holds the gathered [`Catalog`] (scaffold and every installed package).
#[derive(Clone, Debug, Default)]
pub struct SettingsAnswer {
    catalog: Catalog,
}

impl SettingsAnswer {
    /// An answer over `catalog` (an empty catalog answers with an empty list).
    #[must_use]
    pub fn new(catalog: Catalog) -> Self {
        Self { catalog }
    }

    /// The answer over the files of several packages, gathered as [`CatalogFile::gather`] does.
    ///
    /// # Errors
    /// `catalog-clash` and `default-invalid` of [`CatalogFile::gather`].
    pub fn from_files(files: &[&CatalogFile]) -> Result<Self, Coded<SettingCode>> {
        Ok(Self::new(CatalogFile::gather(files)?))
    }

    /// The gathered catalog: a frontend asks its declaration for the words ([`crate::Declaration::label_text`]).
    #[must_use]
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// The data for `app.settings`, with the optional parameter `key` (see the module doc): every owner.
    #[must_use]
    pub fn answer(&self, key: Option<&str>) -> SettingsView {
        self.answer_for(None, key)
    }

    /// The data for `app.settings` of ONE owner (`Some`: only the keys that lie under its prefix, `program.<name>.`; an
    /// owner that declares nothing gives an EMPTY list, no error) or of all (`None`), then narrowed by `key` as in
    /// [`SettingsAnswer::answer`].
    #[must_use]
    pub fn answer_for(&self, owner: Option<&Owner>, key: Option<&str>) -> SettingsView {
        SettingsView::from(&ScopedView::of(&Unasked(&self.catalog), owner, key))
    }
}
