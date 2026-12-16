//! What a building block declares: one [`Declaration`] per setting, gathered in a [`Catalog`].
//!
//! Pattern: Builder (`Declaration::new(..).per_device().human_only()`) + Registry (`Catalog`, refuses duplicates and defaults
//! that do not fit) + Strategy (`Declares`, implemented by every block). The words (name and description, German and
//! English) are NOT in the declaration: it names text objects ([`Declaration::label_text`]); a block without names keeps
//! MF2 texts under [`Declaration::label_key`] and [`Declaration::about_key`] (the suite rule `settings.texts-both`).

use std::collections::BTreeMap;

use fs_types::coded::Coded;

use crate::codes::{SettingCode, keys};
use crate::declared_kind::DeclaredKind;
use crate::declared_texts::DeclaredTexts;
use crate::names::{GroupId, SettingKey};
use crate::program_rules::ProgramRule;
use crate::value::Value;

/// Where a key keeps its profile values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Place {
    /// In the profile files (`$XDG_CONFIG_HOME`), the same on every device of the person once profiles travel.
    #[default]
    Profile,
    /// In the device files (`$XDG_STATE_HOME`): this machine only (scale, a screen-dependent size).
    Device,
}

/// One setting of a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// The key.
    pub key: SettingKey,
    /// The value kind with its limits (fs-types `ValueKind`).
    pub kind: DeclaredKind,
    /// The block's default (the lowest layer). Checked against `kind` by [`Catalog::add`].
    pub default: Value,
    /// The group it is shown in.
    pub group: GroupId,
    /// Where its profile values are kept.
    pub place: Place,
    /// Only a person sees and changes it: for a bot actor (an AI's key) it does not exist (see [`crate::Surface`]).
    pub human_only: bool,
    /// The strictest the owner ships for "may programs change it": the person's rule can only make it stricter
    /// ([`crate::ProgramRules::for_declaration`]). Private: once raised it is never lowered.
    floor: ProgramRule,
    /// The text objects its words are ([`Declaration::label_text`]); empty = the derived keys only.
    pub(crate) texts: DeclaredTexts,
}

impl Declaration {
    /// A setting in `group`, kept in the profile. Every setting can be locked; who may, say the rights (`lock.rs`).
    #[must_use]
    pub fn new(
        key: SettingKey,
        kind: impl Into<DeclaredKind>,
        default: Value,
        group: GroupId,
    ) -> Self {
        Self {
            key,
            kind: kind.into(),
            default,
            group,
            place: Place::Profile,
            human_only: false,
            floor: ProgramRule::May,
            texts: DeclaredTexts::default(),
        }
    }

    /// The strictest answer the owner ships for "may programs change it" ([`Self::global_by_nature`]).
    #[must_use]
    pub fn floor(&self) -> ProgramRule {
        self.floor
    }

    /// By its nature changed globally only (a module's storage or sync keys): no program changes it for itself.
    #[must_use]
    pub fn global_by_nature(mut self) -> Self {
        self.floor = ProgramRule::GlobalOnly;
        self
    }

    /// Kept per device.
    #[must_use]
    pub fn per_device(mut self) -> Self {
        self.place = Place::Device;
        self
    }

    /// Only a person: a bot actor (the AI's own key) finds nothing of it, in no way ([`crate::Surface`]); the answer for a
    /// bot is the one for a key nobody declared (`not-declared`), so it cannot even learn that the key exists. For the
    /// switch of the local AI entry (`fs.mcp.enabled`). A program that runs as the same person on this machine is no
    /// bot: it can do what the person can; the crate neither stops that nor claims to (ADR 0054, open point 1).
    #[must_use]
    pub fn human_only(mut self) -> Self {
        self.human_only = true;
        self
    }

    /// The MF2 key of its name: `setting-label-` and the key with `.` as `-` (`setting-label-fs-shell-language`).
    #[must_use]
    pub fn label_key(&self) -> String {
        format!("setting-label-{}", self.key.as_str().replace('.', "-"))
    }

    /// The MF2 key of its description: `setting-about-` and the key with `.` as `-`.
    #[must_use]
    pub fn about_key(&self) -> String {
        format!("setting-about-{}", self.key.as_str().replace('.', "-"))
    }
}

/// All settings a program knows: its own and those of every block it is made of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    all: BTreeMap<SettingKey, Declaration>,
}

impl Catalog {
    /// An empty catalog.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `d`.
    ///
    /// # Errors
    /// `duplicate-key` when the key is there already; `default-invalid` when the default does not fit the kind.
    pub fn add(&mut self, d: Declaration) -> Result<&mut Self, Coded<SettingCode>> {
        let with_key = |code: SettingCode| Coded::new(code).with_text(keys::KEY, d.key.as_str());
        if self.all.contains_key(&d.key) {
            return Err(with_key(SettingCode::DuplicateKey));
        }
        if !d.kind.fits(&d.default) {
            return Err(with_key(SettingCode::DefaultInvalid));
        }
        self.all.insert(d.key.clone(), d);
        Ok(self)
    }

    /// A catalog of `list`, in order; the first failure stops.
    ///
    /// # Errors
    /// As [`Catalog::add`].
    pub fn of(list: Vec<Declaration>) -> Result<Self, Coded<SettingCode>> {
        let mut c = Self::new();
        for d in list {
            c.add(d)?;
        }
        Ok(c)
    }

    /// The declaration of `key`.
    #[must_use]
    pub fn get(&self, key: &SettingKey) -> Option<&Declaration> {
        self.all.get(key)
    }

    /// Every declaration, ordered by key.
    pub fn iter(&self) -> impl Iterator<Item = &Declaration> {
        self.all.values()
    }
}

/// A building block that has settings. Each block declares only its own keys (owner = itself).
pub trait Declares {
    /// The block's declarations, in the order its settings page shows them.
    ///
    /// # Errors
    /// `key-invalid` when the block builds a bad key (a bug of the block, caught by its own K-test).
    fn declarations(&self) -> Result<Vec<Declaration>, Coded<SettingCode>>;
}
