//! The block `when-input`: one input for one value kind of time, made from a [`WhenSetup`].
//!
//! Pattern: Registry + Factory Method — the value kind's name finds its object ([`crate::kinds`]), the object makes the face;
//! no `match` over the kinds anywhere.

use std::sync::Arc;

use blinc_layout::div::Div;
use fs_components_fields::{KeysAsText, Look, Problem, Say};
use fs_components_mf2::NeutralDateNames;
use fs_components_words::{DateNames, Locale};
use fs_types::ValueKindName;

use crate::Day;
use crate::kinds;
use crate::month::SmallMonth;

/// What an input is made with.
///
/// Pattern: Parameter Object with a Builder.
#[derive(Clone)]
pub struct WhenSetup {
    pub(crate) id: String,
    pub(crate) parts: Vec<String>,
    pub(crate) value: String,
    pub(crate) look: Look,
    pub(crate) field_words: Arc<dyn Say>,
    pub(crate) say: Arc<dyn Say>,
    pub(crate) locale: Locale,
    pub(crate) dates: Arc<dyn DateNames>,
    pub(crate) today: Option<Day>,
    pub(crate) changed: Arc<dyn Fn() + Send + Sync>,
}

impl WhenSetup {
    /// An empty input with the element ids `id`, in `look`: English, the keys as field sentences.
    pub fn new(id: &str, look: Look) -> Self {
        let locale = Locale::english();
        Self {
            id: id.to_owned(),
            parts: Vec::new(),
            value: String::new(),
            look,
            field_words: Arc::new(KeysAsText),
            say: Arc::new(KeysAsText),
            dates: Arc::new(NeutralDateNames),
            locale,
            today: None,
            changed: Arc::new(|| {}),
        }
    }

    /// Start with this stored text.
    #[must_use]
    pub fn value(mut self, text: &str) -> Self {
        text.clone_into(&mut self.value);
        self
    }

    /// Start with these parts as they were typed (see [`WhenFace::parts`]); they win over [`WhenSetup::value`].
    #[must_use]
    pub fn typed(mut self, parts: Vec<String>) -> Self {
        self.parts = parts;
        self
    }

    /// The sentences of the field (`field.*`, `problem.*`) and those of the host, asked before the own words.
    #[must_use]
    pub fn words(mut self, field: Arc<dyn Say>, host: Arc<dyn Say>) -> Self {
        self.field_words = field;
        self.say = host;
        self
    }

    /// The reader's language and the names of weekdays and months in it.
    #[must_use]
    pub fn localised(mut self, locale: &Locale, dates: Arc<dyn DateNames>) -> Self {
        self.dates = dates;
        self.locale = locale.clone();
        self
    }

    /// The day marked as today, where the month opens when the input is empty.
    #[must_use]
    pub fn today(mut self, day: Day) -> Self {
        self.today = Some(day);
        self
    }

    /// Told after every change, typed or chosen.
    #[must_use]
    pub fn on_change(mut self, changed: impl Fn() + Send + Sync + 'static) -> Self {
        self.changed = Arc::new(changed);
        self
    }
}

/// Strategy: one made input, whatever its kind.
pub trait WhenFace: Send + Sync {
    /// The parts as typed now.
    fn parts(&self) -> Vec<String>;
    /// The stored text now (RFC 3339 / RFC 8984; empty when nothing is given).
    fn text(&self) -> String;
    /// What is wrong with it.
    fn problem(&self) -> Option<Problem>;
    /// The element.
    fn build(&self) -> Div;
}

/// The input of a value kind of time with the small month `M`.
pub struct WhenInput;

impl WhenInput {
    /// The input of the value kind `kind`; `None` when it is none of time.
    pub fn of<M: SmallMonth>(kind: &ValueKindName, setup: &WhenSetup) -> Option<Arc<dyn WhenFace>> {
        kinds::registry::<M>()
            .iter()
            .find(|k| k.name().as_ref() == Some(kind))
            .map(|k| k.face(setup))
    }
}
