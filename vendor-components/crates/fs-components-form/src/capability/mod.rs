//! The capabilities (CV-3d, Addendum 2): shared behaviour once, in a state object; a component only draws. A graph, not a
//! tree: a mounted component takes any number of them beside its family and grain. They extend
//! [`crate::component::Mounted`], so they hold in both families.
//!
//! Each file: the state struct (the logic, once), its ports (traits, where something really varies) and the mixin whose
//! default methods only hand over to it.
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern.

mod capabilities;
mod chooses_from;
mod edits;
mod groups;
mod links;
mod listing;
mod on_timeline;
mod orders;
mod pages;
mod shows_many;
mod told;

pub use capabilities::Capabilities;
pub use chooses_from::{Candidates, ChoosesFrom, Pick, Picks};
pub use edits::{Draft, DraftAt, Edits};
pub use groups::{GroupCount, GroupKey, Grouping, Groups};
pub use links::{Edge, Edges, LinkKind, Links};
pub use listing::{Listed, Listing};
pub use on_timeline::{NoWatch, OnTimeline, SpanWatch, TimeWindow, Zoom};
pub use orders::{Destination, Order, Orders};
pub use pages::{PageSource, Pages, Paging, Total};
pub use shows_many::{Picked, Report, ScopeName, Selection, ShowsMany};
pub use told::{Done, Told};
pub(crate) use told::{both, done, lock};
