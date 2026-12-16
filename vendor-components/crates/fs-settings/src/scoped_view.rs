//! The view on the new shape (SN-8): every entry names its value kind and carries the ruling on a write in one scope.
//!
//! Pattern: Strategy ([`SettingsReader`]: who reads) + Value Object (the tree). The component of an entry comes from the
//! value-kind registry by [`SettingEntry::kind`]; what the ruling does to it is TOLD to the element, never asked by it.

use std::collections::BTreeMap;
use std::sync::Arc;

use fs_components_words::TextId;
use fs_kernel_decision::{Reasons, Ruling};
use fs_types::value_kind::{ValueKind, ValueKindName};

use crate::access::Surface;
use crate::catalog_file::owns_key;
use crate::declare::{Catalog, Declaration};
use crate::names::{GroupId, Owner, SettingKey};
use crate::setting_why::SettingWhy;
use crate::write_ask::WriteScope;

/// Pattern: Value Object – the answer of the write rules about one entry ([`Surface::editable`]), kept to be told.
#[derive(Clone, Debug)]
pub struct EntryRuling(Arc<Ruling<(), Reasons<SettingWhy>>>);

impl EntryRuling {
    /// The answer as the rules gave it.
    #[must_use]
    pub fn new(ruling: Ruling<(), Reasons<SettingWhy>>) -> Self {
        Self(Arc::new(ruling))
    }

    /// The four answers of the decision standard, every reason kept.
    #[must_use]
    pub fn ruling(&self) -> &Ruling<(), Reasons<SettingWhy>> {
        &self.0
    }
}

/// Pattern: Strategy – who reads a view: which declarations exist for them and the ruling on each.
pub trait SettingsReader<'a> {
    /// The declarations that exist for this reader, ordered by key.
    fn declared(&self) -> Vec<&'a Declaration>;

    /// The ruling on a write of `key`.
    fn ruling(&self, key: &SettingKey) -> EntryRuling;
}

/// Pattern: Adapter – a [`Surface`] reading in the scope given by the place the form was opened.
pub struct InScope<'v, 'a> {
    surface: &'v Surface<'a>,
    scope: &'v WriteScope,
}

impl<'v, 'a> InScope<'v, 'a> {
    /// `surface` reading in `scope`.
    #[must_use]
    pub fn new(surface: &'v Surface<'a>, scope: &'v WriteScope) -> Self {
        Self { surface, scope }
    }
}

impl<'a> SettingsReader<'a> for InScope<'_, 'a> {
    fn declared(&self) -> Vec<&'a Declaration> {
        self.surface.list()
    }

    fn ruling(&self, key: &SettingKey) -> EntryRuling {
        EntryRuling::new(self.surface.editable(key, self.scope))
    }
}

/// Pattern: Null Object – a catalog read without a view of the settings: nobody had a say (`Nothing`), never a yes.
pub struct Unasked<'a>(pub &'a Catalog);

impl<'a> SettingsReader<'a> for Unasked<'a> {
    fn declared(&self) -> Vec<&'a Declaration> {
        self.0.iter().collect()
    }

    fn ruling(&self, _key: &SettingKey) -> EntryRuling {
        EntryRuling::new(Ruling::Nothing)
    }
}

/// Pattern: Value Object – one declared setting as a reader sees it.
#[derive(Clone, Debug)]
pub struct SettingEntry {
    declaration: Declaration,
    writable: EntryRuling,
}

impl SettingEntry {
    /// The declaration (default, place, text objects, limits of its kind).
    #[must_use]
    pub fn declaration(&self) -> &Declaration {
        &self.declaration
    }

    /// The key.
    #[must_use]
    pub fn key(&self) -> &SettingKey {
        &self.declaration.key
    }

    /// The name of its value kind: what the component registry (`ChooseComponent`) is asked with.
    #[must_use]
    pub fn kind(&self) -> &ValueKindName {
        self.declaration.kind.name()
    }

    /// The ruling on a write in the scope of the view.
    #[must_use]
    pub fn writable(&self) -> &EntryRuling {
        &self.writable
    }
}

/// Pattern: Value Object – one group with its entries.
#[derive(Clone, Debug)]
pub struct ScopedGroup {
    id: GroupId,
    entries: Vec<SettingEntry>,
}

impl ScopedGroup {
    /// The id as declared.
    #[must_use]
    pub fn id(&self) -> &GroupId {
        &self.id
    }

    /// The key of its name: `setting-group-` and the id.
    #[must_use]
    pub fn label_key(&self) -> TextId {
        TextId::new(format!("setting-group-{}", self.id.as_str()))
    }

    /// Its entries, ordered by key. Never empty.
    #[must_use]
    pub fn entries(&self) -> &[SettingEntry] {
        &self.entries
    }
}

/// Pattern: Value Object – the answer to `app.settings` as one reader sees it.
#[derive(Clone, Debug, Default)]
pub struct ScopedView {
    groups: Vec<ScopedGroup>,
}

impl ScopedView {
    /// The groups of `reader`, of one `owner` or of all, narrowed by `key` (a declared setting or a group id; anything
    /// else gives an empty list).
    #[must_use]
    pub fn of(reader: &dyn SettingsReader<'_>, owner: Option<&Owner>, key: Option<&str>) -> Self {
        let mut list = reader.declared();
        list.retain(|d| owner.is_none_or(|o| owns_key(o, d.key.as_str())));
        let exact = key.and_then(|k| list.iter().copied().find(|d| d.key.as_str() == k));
        let mut groups: BTreeMap<&str, (&GroupId, Vec<&Declaration>)> = BTreeMap::new();
        for d in list {
            let wanted = match (key, exact) {
                (None, _) => true,
                (Some(_), Some(one)) => one.key == d.key,
                (Some(k), None) => d.group.as_str() == k,
            };
            if wanted {
                let group = groups.entry(d.group.as_str());
                group.or_insert((&d.group, Vec::new())).1.push(d);
            }
        }
        let entry = |d: &Declaration| SettingEntry {
            declaration: d.clone(),
            writable: reader.ruling(&d.key),
        };
        let groups = groups
            .into_values()
            .map(|(id, list)| ScopedGroup {
                id: id.clone(),
                entries: list.into_iter().map(entry).collect(),
            })
            .collect();
        Self { groups }
    }

    /// The groups, ordered by id. May be empty.
    #[must_use]
    pub fn groups(&self) -> &[ScopedGroup] {
        &self.groups
    }
}
