//! The registry of the marks and the handle the rest of the crate holds.
//!
//! Pattern: Registry – key to object; [`MarkKind`] is a `Copy` reference to one entry.

use std::sync::LazyLock;

use fs_kernel_registry::Registry;

use super::{Mark, arc, area, bar, line, point};
use crate::variants::{ranked, words};

static MARKS: LazyLock<Registry<dyn Mark>> = LazyLock::new(|| {
    let mut r: Registry<dyn Mark> = Registry::new();
    let all: [Box<dyn Mark>; 5] = [
        Box::new(bar::Bar),
        Box::new(line::Line),
        Box::new(area::Area),
        Box::new(point::Point),
        Box::new(arc::Arc),
    ];
    for mark in all {
        let taken = r.register(mark).is_err();
        debug_assert!(!taken, "two marks under one word");
    }
    r
});

/// A mark of the subset (provisional).
#[derive(Clone, Copy)]
pub struct MarkKind(&'static dyn Mark);

#[allow(non_upper_case_globals)]
impl MarkKind {
    /// Rectangles from a baseline.
    pub const Bar: MarkKind = MarkKind(&bar::Bar);
    /// A line through points in order.
    pub const Line: MarkKind = MarkKind(&line::Line);
    /// The area between a line and the baseline.
    pub const Area: MarkKind = MarkKind(&area::Area);
    /// A symbol at each datum.
    pub const Point: MarkKind = MarkKind(&point::Point);
    /// A circle sector (pie, donut).
    pub const Arc: MarkKind = MarkKind(&arc::Arc);

    /// The name Vega-Lite uses.
    pub fn name(self) -> &'static str {
        self.0.key()
    }

    /// Line and area connect their data, so an invalid value breaks the path.
    pub fn is_path(self) -> bool {
        self.0.is_path()
    }

    pub(crate) fn object(self) -> &'static dyn Mark {
        self.0
    }

    /// The mark a spec names.
    pub(crate) fn named(word: &str) -> Option<Self> {
        MARKS.get(word).map(MarkKind)
    }

    /// The supported words, for messages.
    pub(crate) fn words() -> String {
        words(&ranked(&MARKS, Mark::rank))
    }
}

crate::variants::handle!(MarkKind);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::labels::Labels;

    #[test]
    fn every_constant_is_found_by_its_word_and_keeps_its_name() {
        let all = [
            MarkKind::Bar,
            MarkKind::Line,
            MarkKind::Area,
            MarkKind::Point,
            MarkKind::Arc,
        ];
        let l = Labels::default();
        for (mark, label) in all.into_iter().zip(&l.kinds) {
            assert_eq!(MarkKind::named(mark.name()), Some(mark));
            assert_eq!(l.text(&mark.object().text_key()), label);
        }
        assert_eq!(MarkKind::words(), "bar, line, area, point, arc");
        assert_eq!(format!("{:?}", MarkKind::Arc), "Arc");
    }
}
