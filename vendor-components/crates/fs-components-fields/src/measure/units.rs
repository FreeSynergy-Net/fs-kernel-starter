//! The units a measure field offers.
//!
//! Pattern: Strategy behind the trait [`UnitSource`] - the caller (the dimension of the field, a person's settings) says which
//! units are offered and which one is preferred; the components only draw the list. A new source is a new object, nothing here
//! changes.

use fs_types::UnitRef;

/// Where the chooser of a measure field gets its units.
pub trait UnitSource: Send + Sync {
    /// The units offered, in the order they are shown (the units of one dimension, or the currencies a program accepts).
    fn units(&self) -> Vec<UnitRef>;

    /// The unit a NEW value starts with (the person's preferred unit); `None`: none is chosen until the person chooses. It never
    /// changes a value that already has a unit.
    fn preferred(&self) -> Option<UnitRef> {
        None
    }

    /// Whether `unit` is one of the units offered.
    fn offers(&self, unit: &UnitRef) -> bool {
        self.units().contains(unit)
    }
}

/// A fixed list of units, with an optional preferred one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitList {
    units: Vec<UnitRef>,
    preferred: Option<UnitRef>,
}

impl UnitList {
    /// These units, none preferred.
    pub fn new(units: Vec<UnitRef>) -> Self {
        Self {
            units,
            preferred: None,
        }
    }

    /// Start new values in `unit` (it must be in the list, otherwise it is ignored: the chooser never starts outside its list).
    #[must_use]
    pub fn preferring(mut self, unit: &UnitRef) -> Self {
        self.preferred = self.units.contains(unit).then(|| unit.clone());
        self
    }
}

impl UnitSource for UnitList {
    fn units(&self) -> Vec<UnitRef> {
        self.units.clone()
    }

    fn preferred(&self) -> Option<UnitRef> {
        self.preferred.clone()
    }
}
