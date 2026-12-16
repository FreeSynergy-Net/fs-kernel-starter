//! The people of a group and how many of them fit.
//!
//! Pattern: none — plain data, no Blinc type; the view reads it.

/// How present a person is (only shown when the caller knows it).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// Available.
    Online,
    /// Away for now.
    Away,
    /// Do not disturb.
    Busy,
    /// Not there.
    Offline,
}

/// One person: an identity the caller understands, a name, perhaps a picture.
#[non_exhaustive]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    /// Identity for the caller (it finds the person again in `shown()` and `hidden()`); never shown.
    pub key: String,
    /// The name; its initials are shown when there is no picture (or it cannot be loaded).
    pub name: String,
    /// Path or address of a picture.
    pub image: Option<String>,
    /// Presence, if known.
    pub presence: Option<Presence>,
}

impl Person {
    /// A person with a key and a name.
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            ..Self::default()
        }
    }

    /// With a picture.
    #[must_use]
    pub fn with_image(mut self, image: impl Into<String>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// With a presence.
    #[must_use]
    pub fn with_presence(mut self, presence: Presence) -> Self {
        self.presence = Some(presence);
        self
    }
}

/// The size of the circles.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    /// 24 px.
    ExtraSmall,
    /// 32 px.
    Small,
    /// 40 px.
    #[default]
    Medium,
    /// 48 px.
    Large,
    /// 64 px.
    ExtraLarge,
}

/// Most circles ever drawn, whatever `max` says: the rest is counted in the "+N" circle.
pub const MAX_SHOWN: usize = 50;

/// Several people.
#[derive(Clone, Debug, Default)]
pub struct AvatarGroup {
    pub(super) people: Vec<Person>,
    pub(super) max: usize,
    pub(super) size: Size,
    pub(super) id: Option<String>,
}

impl AvatarGroup {
    /// A group of `people`; five circles are shown unless [`AvatarGroup::max`] says otherwise.
    pub fn new(people: Vec<Person>) -> Self {
        Self {
            people,
            max: 5,
            size: Size::default(),
            id: None,
        }
    }

    /// Show at most `max` circles (at most [`MAX_SHOWN`]); the others become one "+N" circle.
    #[must_use]
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// The size of the circles.
    #[must_use]
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The element id of the group (for a program or a test that must find it).
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        self.id = Some(id.to_owned());
        self
    }

    /// What a screen reader says for the row: the names of the people drawn, then `+N` for the ones counted in the last circle
    /// (no words of its own, so it is the same in every language).
    pub fn spoken(&self) -> String {
        let more = format!("+{}", self.hidden().len());
        let mut names: Vec<&str> = self.shown().iter().map(|p| p.name.as_str()).collect();
        if !self.hidden().is_empty() {
            names.push(&more);
        }
        names.join(", ")
    }

    /// How many circles are drawn with a person in them.
    pub fn shown_count(&self) -> usize {
        self.people.len().min(self.max.min(MAX_SHOWN))
    }

    /// The people drawn as circles.
    pub fn shown(&self) -> &[Person] {
        &self.people[..self.shown_count()]
    }

    /// The people counted in the "+N" circle (for a tooltip or a list the caller opens).
    pub fn hidden(&self) -> &[Person] {
        &self.people[self.shown_count()..]
    }
}

/// The letters shown for `name`: [`Monogram::of_name`] of the form contract, the one rule of every round mark.
pub fn initials(name: &str) -> String {
    fs_components_core::referent::Monogram::of_name(name)
        .as_str()
        .to_owned()
}
