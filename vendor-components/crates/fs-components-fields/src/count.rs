//! A number with steps: what its declaration allows, and how each kind of number is counted.
//!
//! Pattern: Strategy behind the trait [`Counting`] – one object per kind of number (`kinds/number.rs`: whole numbers,
//! `kinds/decimal.rs`: numbers with a fraction), picked by [`crate::BasicField::counting`]; the view with the arrows is written once.

/// The declared range of a number (a module parameter's `min`, `max` and step); `None`: not declared.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Steps {
    /// The least value.
    pub min: Option<f64>,
    /// The greatest value.
    pub max: Option<f64>,
    /// How far one step goes; not declared (or not above 0) is 1.
    pub step: Option<f64>,
}

impl Steps {
    /// The declared range.
    pub fn new(min: Option<f64>, max: Option<f64>, step: Option<f64>) -> Self {
        Self { min, max, step }
    }

    /// Whether `n` lies outside the declared ends.
    pub fn excludes(&self, n: f64) -> bool {
        self.min.is_some_and(|m| n < m) || self.max.is_some_and(|m| n > m)
    }
}

/// Pattern: Strategy – how one kind of number is moved by steps.
pub trait Counting: Send + Sync {
    /// `text` moved by `delta` steps and kept inside `steps` and the range of the kind; nothing typed starts at 0. `None`:
    /// `text` is not a number of this kind, or the declared ends leave nothing.
    fn stepped(&self, text: &str, delta: i32, steps: &Steps) -> Option<String>;

    /// Whether a fraction may be typed (the field then takes every character and the rule says what is wrong, so that a typed
    /// `2,5` is never silently read as `25`).
    fn fraction(&self) -> bool {
        false
    }
}
