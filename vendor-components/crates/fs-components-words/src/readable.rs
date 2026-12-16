//! [`Readable`]: anything a person reads, in the reader's language.
//!
//! Pattern: Strategy — components hold a `Readable` and tell it the surroundings; it answers with the sentence and says
//! how the language was chosen ([`Shown`]), so a fallback is never silent.
//!
//! The method is `read`, not `show`: `fs_types::Translated` has its own `show` (it takes a chain) and every text object
//! has `Variants::show` (it answers the unformatted pattern), so a third `show` could not be called without naming the
//! trait.

use fs_types::{BasicValue, Line, Shown, Surroundings};

use crate::{Said, TextId};

/// Pattern: Strategy – anything a person reads, in the reader's language. Components draw `Readable`s, never strings.
pub trait Readable: Send + Sync {
    /// The identifier shown when there is nothing to read.
    fn id(&self) -> TextId;

    /// The sentence for these surroundings and how its language was chosen.
    fn read(&self, around: &Surroundings) -> Shown<Said>;

    /// What to draw: the sentence, or the visible mark with the identifier. Never blank.
    fn said(&self, around: &Surroundings) -> Said {
        self.read(around)
            .into_value()
            .unwrap_or_else(|| Said::missing(&self.id()))
    }
}

/// A line that is already finished text (a title from a catalog, a name a person wrote): no values, no formatting. It
/// has no name of its own, so its missing mark is `(no id)`.
impl Readable for Line {
    fn id(&self) -> TextId {
        TextId::new("")
    }

    fn read(&self, around: &Surroundings) -> Shown<Said> {
        self.show(around.languages())
            .map(|text| Said::found(&Readable::id(self), text.canonical()))
    }
}
