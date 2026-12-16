//! The words of a setting: the names a declaration gives them and what a frontend asks for them.
//!
//! Pattern: Value Object ([`SettingText`]) + Adapter – the named text object first, else the derived key in the words
//! of the owner (a package without names).

use std::collections::BTreeMap;

use fs_components_words::{Args, Common, Readable, Said, TextId, Words};
use fs_types::{Lookup, NameProblem, ObjectName, Surroundings};

use crate::declare::Declaration;
use crate::value::{Kind, Value};

/// The text names of one declaration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeclaredTexts {
    label: Option<ObjectName>,
    about: Option<ObjectName>,
    choices: BTreeMap<String, ObjectName>,
    /// The namespace of the choices that have no line of their own (`style`: the choice `apple` is `style.apple`).
    prefix: Option<String>,
}

impl DeclaredTexts {
    /// The names as a package file writes them.
    pub(crate) fn read(
        label: Option<&str>,
        about: Option<&str>,
        choices: &BTreeMap<String, String>,
        prefix: Option<&str>,
    ) -> Result<Self, NameProblem> {
        if let Some(space) = prefix {
            ObjectName::parse(&format!("{space}.x"))?;
        }
        Ok(Self {
            label: label.map(ObjectName::parse).transpose()?,
            about: about.map(ObjectName::parse).transpose()?,
            choices: choices
                .iter()
                .map(|(choice, name)| Ok((choice.clone(), ObjectName::parse(name)?)))
                .collect::<Result<_, NameProblem>>()?,
            prefix: prefix.map(str::to_owned),
        })
    }

    fn of_choice(&self, choice: &str) -> Option<ObjectName> {
        self.choices.get(choice).cloned().or_else(|| {
            let space = self.prefix.as_ref()?;
            ObjectName::parse(&format!("{space}.{choice}")).ok()
        })
    }
}

/// One word of a setting (its name, its description, the name of a choice).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingText {
    named: Option<Common>,
    derived: TextId,
}

impl SettingText {
    fn new(named: Option<ObjectName>, derived: String) -> Self {
        Self {
            named: named.map(Common::new),
            derived: TextId::new(derived),
        }
    }

    /// What to draw: the text object of the shared sets in `around`; where there is none, the derived key in `owner`
    /// (the words of the declaring package, in the reader's language). Never blank.
    #[must_use]
    pub fn said(&self, around: &Surroundings, owner: &dyn Words) -> Said {
        let Some(named) = &self.named else {
            return owner.say(&self.derived, &Args::new());
        };
        if let Lookup::Found(text) = named.find(around) {
            return text.said(around);
        }
        let by_key = owner.say(&self.derived, &Args::new());
        if by_key.is_found() {
            by_key
        } else {
            named.said(around)
        }
    }
}

impl Declaration {
    /// With the text objects of its name and its description (shared words by their `common.*` name).
    #[must_use]
    pub fn named(mut self, label: ObjectName, about: ObjectName) -> Self {
        self.texts.label = Some(label);
        self.texts.about = Some(about);
        self
    }

    /// Its name.
    #[must_use]
    pub fn label_text(&self) -> SettingText {
        SettingText::new(self.texts.label.clone(), self.label_key())
    }

    /// Its description.
    #[must_use]
    pub fn about_text(&self) -> SettingText {
        SettingText::new(self.texts.about.clone(), self.about_key())
    }

    /// Every choice it offers with the name of that choice, in the order of the list; empty for other kinds.
    #[must_use]
    pub fn choice_texts(&self) -> Vec<(Value, SettingText)> {
        let Kind::Choice { keys } = Kind::from(&self.kind) else {
            return Vec::new();
        };
        keys.into_iter()
            .map(|key| {
                let text = SettingText::new(self.texts.of_choice(&key), self.choice_key(&key));
                (Value::Choice(key), text)
            })
            .collect()
    }
}
