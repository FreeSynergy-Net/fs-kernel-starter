//! The data of the answer to `app.settings`: groups, entries, kinds and defaults as plain values.
//!
//! Pattern: Value Object (immutable, comparable data; nothing here draws, stores or decides). The answer is built by
//! [`crate::SettingsAnswer`]; a frontend (the form `settings`) only reads it. The words are NOT in it: every text is an MF2
//! key (`label_key`, `about_key`, the key of a choice, the key of a group), the frontend looks them up in its language.
//!
//! The tree: [`SettingsView`] -> [`GroupView`] (one per group id, sorted) -> [`EntryView`] (sorted by key). An empty list
//! of groups is a valid answer (a program without settings, or a key nobody declared).

// the old shape names itself
#![allow(deprecated)]

use crate::{Kind, Place, Raw, ScopedView, SettingEntry};

/// The answer to `app.settings`: the groups of the gathered catalog, filtered by the optional `key`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsView {
    /// The groups, sorted by id. May be empty.
    pub groups: Vec<GroupView>,
}

/// One group of settings (`look`, `open`, ...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupView {
    /// The id of the group as declared.
    pub id: String,
    /// The MF2 key of its name: `setting-group-` and the id.
    pub label_key: String,
    /// Its entries, sorted by key. Never empty.
    pub entries: Vec<EntryView>,
}

/// One declared setting with its default (old shape, an adapter over [`SettingEntry`]).
#[derive(Clone, Debug, PartialEq, Eq)]
#[deprecated(note = "use SettingEntry: it names the value kind and carries the write ruling")]
pub struct EntryView {
    /// The key (`fs.look.theme`).
    pub key: String,
    /// The kind and its limits.
    pub kind: EntryKind,
    /// The default value in its primitive form (boolean, integer, string).
    pub default: Raw,
    /// Kept per device (`true`) or in the profile (`false`).
    pub per_device: bool,
    /// Only a person sees and changes it.
    pub human_only: bool,
    /// The MF2 key of its name.
    pub label_key: String,
    /// The MF2 key of its description.
    pub about_key: String,
}

/// The kind of an entry; mirrors the closed kinds of `fs-settings` (old shape).
#[derive(Clone, Debug, PartialEq, Eq)]
#[deprecated(note = "the component comes from the value-kind registry by SettingEntry::kind")]
pub enum EntryKind {
    /// Yes or no.
    Flag,
    /// A whole number in `min..=max`.
    Whole {
        /// The smallest allowed.
        min: i64,
        /// The largest allowed.
        max: i64,
    },
    /// One of a list.
    Choice {
        /// The allowed keys, with the MF2 key of each name.
        choices: Vec<ChoiceView>,
    },
    /// A BCP 47 language tag.
    Language,
    /// An IANA time zone name.
    Zone,
    /// One line of text.
    Text {
        /// The most characters allowed.
        max_chars: u32,
    },
    /// A kind a newer `fs-settings` may add (an answer read from elsewhere); the frontend shows the default only. This crate maps every kind it has.
    Unknown,
}

/// One choice of a [`EntryKind::Choice`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceView {
    /// The key of the choice (the value that is stored).
    pub key: String,
    /// The MF2 key of its name.
    pub label_key: String,
}

impl EntryKind {
    /// The kind of `kind`; `label_of` gives the MF2 key of a choice.
    pub(crate) fn of(kind: &Kind, label_of: &dyn Fn(&str) -> String) -> Self {
        match kind {
            Kind::Flag => Self::Flag,
            Kind::Whole { min, max } => Self::Whole {
                min: *min,
                max: *max,
            },
            Kind::Choice { keys } => Self::Choice {
                choices: keys
                    .iter()
                    .map(|k| ChoiceView {
                        key: k.clone(),
                        label_key: label_of(k),
                    })
                    .collect(),
            },
            Kind::Language => Self::Language,
            Kind::Zone => Self::Zone,
            Kind::Text { max_chars } => Self::Text {
                max_chars: *max_chars,
            },
        }
    }
}

/// The one way from the new shape to the old one: the ruling is dropped, the old shape never had one.
impl From<&ScopedView> for SettingsView {
    fn from(view: &ScopedView) -> Self {
        let groups = view.groups().iter().map(|group| GroupView {
            id: group.id().as_str().to_owned(),
            label_key: group.label_key().as_str().to_owned(),
            entries: group.entries().iter().map(EntryView::from).collect(),
        });
        Self {
            groups: groups.collect(),
        }
    }
}

impl From<&SettingEntry> for EntryView {
    fn from(entry: &SettingEntry) -> Self {
        let d = entry.declaration();
        Self {
            key: d.key.as_str().to_owned(),
            kind: EntryKind::of(&Kind::from(&d.kind), &|c| d.choice_key(c)),
            default: d.default.to_raw(),
            per_device: matches!(d.place, Place::Device),
            human_only: d.human_only,
            label_key: d.label_key(),
            about_key: d.about_key(),
        }
    }
}
