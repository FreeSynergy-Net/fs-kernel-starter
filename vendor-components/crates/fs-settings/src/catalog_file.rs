//! The settings of a package as data: `catalog/settings.toml`, read into the [`Declaration`]s of the existing [`Catalog`].
//!
//! Pattern: Registry + Adapter. The file is the adapter onto [`Declares`]; [`Catalog`] stays the registry. It is NOT a
//! free plugin registry: the reader knows only the closed list of value kinds of [`DeclaredKind`]; what it does not know it refuses (serde
//! `deny_unknown_fields` on every level), it never takes it silently. The `schema` of an entry is a real subset of JSON
//! Schema 2020-12 (`type`, `enum`, `default`, `minimum`, `maximum`, `maxLength`, plus the own `format: "bcp47"`).
//!
//! The file can only DESCRIBE a setting. The order of the layers stays in [`crate::resolve`], and who may lock stays a
//! right of fs-access: the file has no field for either, so a package cannot give itself one (such a field is refused).
//! The words are not in the file, only their names (`label`, `about`, `choice-texts`, `choice-prefix`:
//! [`Declaration::label_text`]); without names the derived keys count ([`Declaration::label_key`] and its siblings).

use fs_types::coded::Coded;
use std::collections::BTreeMap;

use serde::Deserialize;

use crate::catalog_schema::{SchemaProblem, SchemaRaw, read_schema};
use crate::codes::{SettingCode, keys};
use crate::declare::{Catalog, Declaration, Declares};
use crate::declared_texts::DeclaredTexts;
use crate::names::{GroupId, Owner, OwnerKind, SettingKey};
use crate::value::{Kind, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileRaw {
    version: String,
    #[serde(rename = "setting")]
    settings: Vec<EntryRaw>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryRaw {
    owner: String,
    key: String,
    schema: SchemaRaw,
    group: String,
    #[serde(default)]
    place: PlaceRaw,
    #[serde(default, rename = "human-only")]
    human_only: bool,
    #[serde(default, rename = "enum-from")]
    enum_from: Option<String>,
    #[serde(default, rename = "by-nature")]
    by_nature: Option<ByNatureRaw>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    about: Option<String>,
    #[serde(default, rename = "choice-texts")]
    choice_texts: BTreeMap<String, String>,
    #[serde(default, rename = "choice-prefix")]
    choice_prefix: Option<String>,
}

/// `by-nature`: the one word there is; any other is an unknown field value and refused.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum ByNatureRaw {
    Global,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum PlaceRaw {
    #[default]
    Profile,
    Device,
}

/// The declarations of one package file, checked as a [`Catalog`] is (no duplicate key, every default fits its kind).
/// Every entry names its own owner (area): one package may declare several (`fs.open`, `fs.rpc`, `fs.mcp`).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogFile {
    pub(crate) file: String,
    owners: Vec<Owner>,
    pub(crate) list: Vec<Declaration>,
    /// Entries whose choices come from a source (`enum-from`): key and source, until [`CatalogFile::fill`].
    pub(crate) open: BTreeMap<SettingKey, String>,
}

/// Keys that are safety switches: a file may declare them only as a flag, off by default, and `human-only`. A file can
/// therefore never switch one on (`fs.mcp.enabled`, "MCP only a person", ADR 0054).
const PROTECTED: &[&str] = &["fs.mcp.enabled"];

impl CatalogFile {
    /// Reads `text`; `file` names the file (the package) in a failure and in [`CatalogFile::gather`].
    ///
    /// # Errors
    /// `catalog-invalid` (`file`, `cause` = `toml`: no TOML; `field`: unknown, missing or mistyped field; `owner`: an
    /// entry has no owner, or a key outside its own; `schema`: no `schema` of the closed list, or `enum` together with `enum-from`; `enum-from`: no `<source>:<name>` form; `protected`: a safety
    /// switch that is not off, flag, human-only and `place: device`; `text`: a text name that is none), `key-invalid`, `default-invalid`, `duplicate-key`.
    pub fn parse(text: &str, file: &str) -> Result<Self, Coded<SettingCode>> {
        let bad = |cause: &str| {
            Coded::new(SettingCode::CatalogInvalid)
                .with_text(keys::FILE, file)
                .with_text(keys::CAUSE, cause)
        };
        let table: toml::Table = text.parse().map_err(|_| bad("toml"))?;
        let raw = FileRaw::deserialize(table).map_err(|_| bad("field"))?;
        if raw.version != "0.1" {
            return Err(bad("field"));
        }
        let mut owners = Vec::new();
        let mut list = Vec::with_capacity(raw.settings.len());
        let mut pending = BTreeMap::new();
        for e in raw.settings {
            let owner = read_owner(&e.owner).ok_or_else(|| bad("owner"))?;
            let key = SettingKey::parse(&e.key)?;
            if !owns_key(&owner, &e.key) {
                return Err(bad("owner").with_text(keys::KEY, e.key));
            }
            let open = match e.enum_from.as_deref() {
                None => None,
                Some(f) if valid_from(f) && e.schema.choices.is_none() => Some(f.to_owned()),
                Some(f) if valid_from(f) => {
                    return Err(bad("schema").with_text(keys::KEY, key.as_str()));
                }
                Some(_) => return Err(bad("enum-from").with_text(keys::KEY, key.as_str())),
            };
            let (kind, default) = read_schema(&e.schema, open.is_some()).map_err(|c| match c {
                SchemaProblem::Schema => bad("schema").with_text(keys::KEY, key.as_str()),
                SchemaProblem::Default => {
                    Coded::new(SettingCode::DefaultInvalid).with_text(keys::KEY, key.as_str())
                }
            })?;
            if PROTECTED.contains(&key.as_str())
                && !(kind == Kind::Flag
                    && default == Value::Flag(false)
                    && e.human_only
                    && matches!(e.place, PlaceRaw::Device))
            {
                return Err(bad("protected").with_text(keys::KEY, key.as_str()));
            }
            let mut d = Declaration::new(key, kind, default, GroupId::new(&e.group)?);
            if matches!(e.place, PlaceRaw::Device) {
                d = d.per_device();
            }
            if let Some(ByNatureRaw::Global) = e.by_nature {
                d = d.global_by_nature();
            }
            d.texts = DeclaredTexts::read(
                e.label.as_deref(),
                e.about.as_deref(),
                &e.choice_texts,
                e.choice_prefix.as_deref(),
            )
            .map_err(|_| bad("text").with_text(keys::KEY, d.key.as_str()))?;
            if let Some(from) = open {
                pending.insert(d.key.clone(), from);
            }
            list.push(if e.human_only { d.human_only() } else { d });
            if !owners.contains(&owner) {
                owners.push(owner);
            }
        }
        Catalog::of(list.clone())?;
        owners.sort();
        Ok(Self {
            file: file.to_owned(),
            owners,
            list,
            open: pending,
        })
    }

    /// The owners (areas) named by the entries, sorted, each once.
    #[must_use]
    pub fn owners(&self) -> &[Owner] {
        &self.owners
    }

    /// The name of the file (package) it was read under.
    #[must_use]
    pub fn file(&self) -> &str {
        &self.file
    }

    /// One [`Catalog`] of the files of several packages. The same key in two of them is `catalog-clash` with the names
    /// of BOTH files (`key`, `first`, `second`): nothing is overwritten, no file wins.
    ///
    /// # Errors
    /// `catalog-clash`; `catalog-invalid` (`enum-from`) for a file not yet filled; `default-invalid` as [`Catalog::add`].
    pub fn gather(files: &[&CatalogFile]) -> Result<Catalog, Coded<SettingCode>> {
        let mut all = Catalog::new();
        for f in files {
            f.check_filled()?;
        }
        let mut from: BTreeMap<SettingKey, &str> = BTreeMap::new();
        for f in files {
            for d in &f.list {
                if let Some(first) = from.get(&d.key) {
                    return Err(Coded::new(SettingCode::CatalogClash)
                        .with_text(keys::KEY, d.key.as_str())
                        .with_text(keys::FIRST, *first)
                        .with_text(keys::SECOND, f.file.as_str()));
                }
                from.insert(d.key.clone(), f.file.as_str());
                all.add(d.clone())?;
            }
        }
        Ok(all)
    }
}

/// Whether `key` lies under the prefix of `owner` (`<prefix>.<name>.`): the reading of [`read_owner`] the other way round.
pub(crate) fn owns_key(owner: &Owner, key: &str) -> bool {
    key.strip_prefix(owner.kind().prefix())
        .and_then(|r| r.strip_prefix('.'))
        .and_then(|r| r.strip_prefix(owner.name()))
        .is_some_and(|r| r.starts_with('.'))
}

/// `fs.open` as an [`Owner`]; anything that is no `<prefix>.<name>` of the closed list is `None`.
fn read_owner(text: &str) -> Option<Owner> {
    let (prefix, name) = text.split_once('.')?;
    Owner::new(OwnerKind::of_prefix(prefix)?, name).ok()
}

impl Declares for CatalogFile {
    /// # Errors
    /// `catalog-invalid` (`cause` = `enum-from`, `key`) while an entry still waits for its choices: [`CatalogFile::fill`] first.
    fn declarations(&self) -> Result<Vec<Declaration>, Coded<SettingCode>> {
        self.check_filled()?;
        Ok(self.list.clone())
    }
}

impl Declaration {
    /// The MF2 key of the name of one choice: `setting-choice-`, the key with `.` as `-`, `-`, the choice
    /// (`setting-choice-fs-open-when-open-tab`).
    #[must_use]
    pub fn choice_key(&self, choice: &str) -> String {
        format!(
            "setting-choice-{}-{}",
            self.key.as_str().replace('.', "-"),
            choice.replace('.', "-")
        )
    }
}

/// `enum-from` is `<source>:<name>`, both parts not empty; whether the source exists is for the [`crate::ChoiceSource`].
fn valid_from(text: &str) -> bool {
    text.split_once(':')
        .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
}
