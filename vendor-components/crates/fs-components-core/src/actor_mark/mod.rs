//! The mark of an actor beside a name: the channel `mark` of the forms `rows` and `single-record` carries the key of the actor's
//! kind (`core.ai`); its words and its symbol are decided here and nowhere else.
//!
//! Pattern: Strategy behind a Registry – one object per kind ([`ActorKindMark`]); a new kind is a new object and one line in
//! [`ActorMarks::standard`], no reader asks which kind it is.

mod element;
mod kinds;
mod marks;

pub use element::{STYLES, beside, element};
pub use kinds::{ActorKindMark, Ai, KindKey};
pub use marks::{ActorMarks, MARK, Mark, Marks, TEXTS};
