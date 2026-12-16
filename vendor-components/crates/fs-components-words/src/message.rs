//! [`Message`]: a user interface text with values and plural, one name, all languages inside; and the shared set.
//!
//! Pattern: Value Object that extends [`TextObject`] by delegation (the text object of the base, with [`Pattern`]s as
//! values and a note for translators); [`CommonTexts`] is the base's Flyweight registry and [`Extends`] its Decorator.

use std::sync::Arc;

use fs_types::{
    CommonSet, Coverage, Language, Line, Lookup, ObjectName, Override, Ref, Required, Shown,
    Surroundings, TextObject, Variants,
};

use crate::{Args, Pattern, Readable, Said, TextId};

/// Pattern: Value Object – a [`TextObject`] of patterns plus what it means.
#[derive(Debug, Clone)]
pub struct Message {
    text: TextObject<Pattern>,
    meaning: Line,
}

impl Message {
    /// The message of this text object; `meaning` tells a translator what it is for (English).
    pub fn new(text: TextObject<Pattern>, meaning: Line) -> Self {
        Self { text, meaning }
    }

    /// The text object it extends (name and all languages).
    pub fn text(&self) -> &TextObject<Pattern> {
        &self.text
    }

    /// What it means, for translators.
    pub fn meaning(&self) -> &Line {
        &self.meaning
    }
}

impl Variants for Message {
    type Value = Pattern;
    type On = Language;

    fn name(&self) -> &ObjectName {
        self.text.name()
    }

    fn show(&self, around: &Surroundings) -> Shown<&Pattern> {
        self.text.show(around)
    }

    fn covers(&self, required: &Required) -> Coverage {
        self.text.covers(required)
    }
}

fn id_of(name: &ObjectName) -> TextId {
    TextId::new(name.as_str())
}

/// The one way a text of patterns is read: choose the language, then the winning pattern fills itself.
fn read_filled<K>(text: &K, around: &Surroundings, args: &Args) -> Shown<Said>
where
    K: Variants<Value = Pattern, On = Language>,
{
    let id = id_of(text.name());
    text.show(around).map(|pattern| pattern.fill(&id, args))
}

impl Readable for Message {
    fn id(&self) -> TextId {
        id_of(self.name())
    }

    fn read(&self, around: &Surroundings) -> Shown<Said> {
        read_filled(self, around, &Args::new())
    }
}

/// Pattern: Value Object – a message and the values of this one sentence.
#[derive(Debug, Clone)]
pub struct Sentence {
    message: Arc<Message>,
    args: Args,
}

impl Sentence {
    /// `message` filled with `args`.
    pub fn new(message: Arc<Message>, args: Args) -> Self {
        Self { message, args }
    }
}

impl Readable for Sentence {
    fn id(&self) -> TextId {
        Readable::id(self.message.as_ref())
    }

    fn read(&self, around: &Surroundings) -> Shown<Said> {
        read_filled(self.message.as_ref(), around, &self.args)
    }
}

/// The shared texts (`common.cancel`, `common.new.verb`): one object per meaning.
pub type CommonTexts = CommonSet<Message>;

/// A reference to a shared text. Never a copy.
pub type Common = Ref<Message>;

/// A local text that changes a shared one: its own languages win, the rest is the shared one. Needs a reason.
pub type Extends = Override<Message>;

impl Readable for Common {
    fn id(&self) -> TextId {
        id_of(self.name())
    }

    /// Found in the shared sets of the surroundings; an unknown name is `Missing` and [`Readable::said`] shows it.
    fn read(&self, around: &Surroundings) -> Shown<Said> {
        match self.find(around) {
            Lookup::Found(message) => message.read(around),
            Lookup::Unknown { .. } => Shown::missing(),
        }
    }

    /// As [`Readable::said`], and the mark of an unknown name keeps the near names ([`Said::nearest`]): a `Shown`
    /// without a value cannot carry them.
    fn said(&self, around: &Surroundings) -> Said {
        match self.find(around) {
            Lookup::Found(message) => message.said(around),
            Lookup::Unknown { nearest, .. } => Said::unknown(&Readable::id(self), nearest),
        }
    }
}

impl Readable for Extends {
    fn id(&self) -> TextId {
        id_of(self.name())
    }

    fn read(&self, around: &Surroundings) -> Shown<Said> {
        read_filled(self, around, &Args::new())
    }
}
