//! The plain data of the timeline: items, dependencies, zoom.
//!
//! Pattern: Value object — small immutable types the host fills; days are already in the zone the
//! reader sees (`Day` and `Tone` are those of `fs-components-calendar-grid`, same rev).

pub use fs_components_calendar_grid::{Day, Tone};

/// What an item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A bar from `start` to `end` (both days inclusive), `progress` percent done (0..=100).
    Bar {
        /// First day.
        start: Day,
        /// Last day.
        end: Day,
        /// Percent done.
        progress: u8,
    },
    /// A mark on one day.
    Milestone {
        /// The day.
        day: Day,
    },
}

/// One row of the timeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Identity, handed back by `select_item`.
    pub key: String,
    /// Title, already text.
    pub title: String,
    /// Bar or milestone.
    pub kind: Kind,
    /// Colour slot.
    pub tone: Tone,
    /// The lane (channel `lane` of the form `bars-in-time`): items of one lane stand together under its heading. `None` = no lane.
    pub lane: Option<String>,
    /// The state code (channel `state`): how the bar is coloured and filled, see [`crate::bars::state_look`]. `None` = the tone of the item.
    pub state: Option<String>,
}

impl Item {
    /// A bar.
    pub fn bar(key: &str, title: &str, start: Day, end: Day, progress: u8) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            kind: Kind::Bar {
                start,
                end: end.max(start),
                progress: progress.min(100),
            },
            tone: Tone::Accent,
            lane: None,
            state: None,
        }
    }

    /// A milestone.
    pub fn milestone(key: &str, title: &str, day: Day) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            kind: Kind::Milestone { day },
            tone: Tone::Accent,
            lane: None,
            state: None,
        }
    }

    /// The same item in another colour slot.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The same item in a lane.
    #[must_use]
    pub fn lane(mut self, lane: &str) -> Self {
        self.lane = Some(lane.into());
        self
    }

    /// The same item with a state code (see [`crate::bars::state_look`]).
    #[must_use]
    pub fn state(mut self, state: &str) -> Self {
        self.state = Some(state.into());
        self
    }

    /// First and last day the item covers.
    pub fn span(&self) -> (Day, Day) {
        match self.kind {
            Kind::Bar { start, end, .. } => (start, end),
            Kind::Milestone { day } => (day, day),
        }
    }
}

/// `to` can start only after `from` ends (finish to start); drawn as an arrow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// Key of the item that comes first.
    pub from: String,
    /// Key of the item that follows.
    pub to: String,
}

pub use crate::zooms::Zoom;
