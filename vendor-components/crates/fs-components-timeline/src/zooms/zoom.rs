//! The registry of the zoom steps and the handle the callers hold.
//!
//! Pattern: Registry – key to object; [`Zoom`] is a `Copy` reference to one entry.

use std::fmt;
use std::sync::LazyLock;

use fs_kernel_registry::Registry;

use super::{ZoomStep, day, month, week};

static STEPS: LazyLock<Registry<dyn ZoomStep>> = LazyLock::new(|| {
    let mut r: Registry<dyn ZoomStep> = Registry::new();
    let all: [Box<dyn ZoomStep>; 3] = [
        Box::new(day::Day),
        Box::new(week::Week),
        Box::new(month::Month),
    ];
    for step in all {
        let taken = r.register(step).is_err();
        debug_assert!(!taken, "two zoom steps under one word");
    }
    r
});

static ORDERED: LazyLock<Vec<Zoom>> = LazyLock::new(|| {
    let mut all: Vec<Zoom> = STEPS.iter().map(Zoom).collect();
    // stable: equal widths keep the key order of the registry
    all.sort_by(|a, b| b.0.px_per_day().total_cmp(&a.0.px_per_day()));
    all
});

/// How much one day is worth in pixels.
#[derive(Clone, Copy)]
pub struct Zoom(&'static dyn ZoomStep);

#[allow(non_upper_case_globals)]
impl Zoom {
    /// One day is wide enough to name.
    pub const Day: Zoom = Zoom(&day::Day);
    /// Weeks are named.
    pub const Week: Zoom = Zoom(&week::Week);
    /// Months are named.
    pub const Month: Zoom = Zoom(&month::Month);

    /// All levels, fine to coarse.
    pub fn all() -> &'static [Zoom] {
        &ORDERED
    }

    /// Name for translation keys and element ids.
    pub fn name(self) -> &'static str {
        self.0.key()
    }

    /// Pixels per day.
    pub fn px_per_day(self) -> f32 {
        self.0.px_per_day()
    }

    /// One level finer (or the same at the end).
    #[must_use]
    pub fn finer(self) -> Self {
        Self::all()[self.place().saturating_sub(1)]
    }

    /// One level coarser (or the same at the end).
    #[must_use]
    pub fn coarser(self) -> Self {
        Self::all().get(self.place() + 1).copied().unwrap_or(self)
    }

    fn place(self) -> usize {
        Self::all().iter().take_while(|&&z| z != self).count()
    }

    pub(crate) fn object(self) -> &'static dyn ZoomStep {
        self.0
    }
}

impl PartialEq for Zoom {
    fn eq(&self, other: &Self) -> bool {
        self.0.key() == other.0.key()
    }
}

impl Eq for Zoom {}

impl std::hash::Hash for Zoom {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.key().hash(state);
    }
}

impl fmt::Debug for Zoom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_run_from_fine_to_coarse_and_stop_at_the_ends() {
        let all = [Zoom::Day, Zoom::Week, Zoom::Month];
        assert_eq!(Zoom::all(), all);
        assert_eq!(all.map(Zoom::name), ["day", "week", "month"]);
        assert_eq!(all.map(Zoom::finer), [Zoom::Day, Zoom::Day, Zoom::Week]);
        assert_eq!(
            all.map(Zoom::coarser),
            [Zoom::Week, Zoom::Month, Zoom::Month]
        );
        assert_eq!(all.map(|z| z.object().month_row()), [true, true, false]);
        assert_eq!(format!("{:?}", Zoom::Week), "Week");
    }
}
