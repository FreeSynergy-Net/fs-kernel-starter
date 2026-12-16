//! The registry of the views and the handle the callers hold.
//!
//! Pattern: Registry – key to object; [`Mode`] is a `Copy` reference to one entry.

use std::fmt;
use std::sync::LazyLock;

use fs_components_core::view_choice::ViewName;
use fs_kernel_registry::Registry;
use fs_types::CheckedName;

use super::{CalendarView, agenda, day, month, week};

static VIEWS: LazyLock<Registry<dyn CalendarView>> = LazyLock::new(|| {
    let mut r: Registry<dyn CalendarView> = Registry::new();
    let all: [Box<dyn CalendarView>; 4] = [
        Box::new(month::Month),
        Box::new(week::Week),
        Box::new(day::Day),
        Box::new(agenda::Agenda),
    ];
    for view in all {
        let taken = r.register(view).is_err();
        debug_assert!(!taken, "two views under one word");
    }
    r
});

static RANKED: LazyLock<Vec<Mode>> = LazyLock::new(|| {
    let mut all: Vec<Mode> = VIEWS.iter().map(Mode).collect();
    // stable: equal ranks keep the key order of the registry
    all.sort_by_key(|m| m.0.rank());
    all
});

/// Which grid is shown.
#[derive(Clone, Copy)]
pub struct Mode(&'static dyn CalendarView);

#[allow(non_upper_case_globals)]
impl Mode {
    /// Six weeks of day cells.
    pub const Month: Mode = Mode(&month::Month);
    /// Seven day columns with a time axis.
    pub const Week: Mode = Mode(&week::Week);
    /// One day column with a time axis.
    pub const Day: Mode = Mode(&day::Day);
    /// The items of the next days as a list by day, days without items left out.
    pub const Agenda: Mode = Mode(&agenda::Agenda);

    /// All modes, in the order of the toolbar.
    pub fn all() -> &'static [Mode] {
        &RANKED
    }

    /// Name used in the ids of the words (`calendar-view-<name>`) and of the elements.
    pub fn name(self) -> &'static str {
        self.0.key()
    }

    /// The mode that draws `view`; `None` = not a view of this block.
    pub fn of(view: &ViewName) -> Option<Mode> {
        Self::all()
            .iter()
            .copied()
            .find(|m| m.name() == view.as_str())
    }

    /// The views this block can draw, in the order of the toolbar (the key `views` of `calendar-grid` in the contract).
    pub fn view_names() -> Vec<ViewName> {
        Self::all().iter().map(|m| m.view_name()).collect()
    }

    /// The view word of this mode.
    pub(crate) fn view_name(self) -> ViewName {
        ViewName::parse(self.name()).expect("a registry key is a view word")
    }

    pub(crate) fn object(self) -> &'static dyn CalendarView {
        self.0
    }
}

impl PartialEq for Mode {
    fn eq(&self, other: &Self) -> bool {
        self.0.key() == other.0.key()
    }
}

impl Eq for Mode {}

impl std::hash::Hash for Mode {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.key().hash(state);
    }
}

impl fmt::Debug for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toolbar_order_names_and_traits_of_the_views_hold() {
        let all = [Mode::Month, Mode::Week, Mode::Day, Mode::Agenda];
        assert_eq!(Mode::all(), all);
        assert_eq!(all.map(Mode::name), ["month", "week", "day", "agenda"]);
        assert_eq!(all.map(|m| m.object().arrow_days()), [7, 0, 0, 1]);
        assert_eq!(all.map(|m| m.object().timed()), [false, true, true, false]);
        assert_eq!(
            all.map(|m| m.object().has_mini()),
            [true, false, false, false]
        );
        assert_eq!(format!("{:?}", Mode::Agenda), "Agenda");
    }
}
