//! The aggregate operations, one object each.
//!
//! Pattern: Strategy + Registry – one unit struct per operation behind [`Reducer`]; [`Aggregate`] is the small `Copy` handle
//! the rest of the crate and the callers hold. A new operation is a new object, its handle constant and its `register` line.

use std::fmt;
use std::sync::LazyLock;

use fs_kernel_registry::{Keyed, Registry};

use crate::labels::Labels;
use crate::variants::{ranked, words};

/// Pattern: Strategy – one aggregate operation. Order rule: messages list the operations by `rank`, the key breaks a tie.
pub(crate) trait Reducer: Keyed + fmt::Debug + Send + Sync {
    /// Place in the lists of supported operations.
    fn rank(&self) -> u16;
    /// Further words the spec may use.
    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }
    /// It counts rows: no field is needed and the result is a number whatever type is written.
    fn counts_rows(&self) -> bool {
        false
    }
    /// One group's value from its valid numbers and its number of rows; `None` when there is none.
    fn reduce(&self, values: &[f64], rows: usize) -> Option<f64>;
    /// The one number a category is sorted by, from at least one value.
    fn sort_key(&self, values: &[f64]) -> f64 {
        values.iter().sum()
    }
    /// The text key of the title.
    fn text_key(&self) -> String {
        format!("chart.aggregate.{}", self.key())
    }
    /// The title of an axis or column over `field`.
    fn title(&self, field: &str, l: &Labels) -> String {
        Labels::fill(l.text(&self.text_key()), &[("field", field)])
    }
}

macro_rules! keyed {
    ($($variant:ident => $word:literal),+) => {$(
        #[derive(Debug)]
        struct $variant;
        impl Keyed for $variant {
            fn key(&self) -> &str {
                $word
            }
        }
    )+};
}

keyed!(Count => "count", Sum => "sum", Mean => "mean", Min => "min", Max => "max");

impl Reducer for Count {
    fn rank(&self) -> u16 {
        10
    }
    fn counts_rows(&self) -> bool {
        true
    }
    fn reduce(&self, _: &[f64], rows: usize) -> Option<f64> {
        Some(rows as f64)
    }
    fn title(&self, _: &str, l: &Labels) -> String {
        l.text(&self.text_key()).to_string()
    }
}

impl Reducer for Sum {
    fn rank(&self) -> u16 {
        20
    }
    fn reduce(&self, values: &[f64], _: usize) -> Option<f64> {
        // `+ 0.0`: a sum of negative zeros is written as zero
        (!values.is_empty()).then(|| values.iter().sum::<f64>() + 0.0)
    }
}

impl Reducer for Mean {
    fn rank(&self) -> u16 {
        30
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["average"]
    }
    fn reduce(&self, values: &[f64], _: usize) -> Option<f64> {
        // without overflowing on huge values: each term is divided first
        let n = values.len() as f64;
        (!values.is_empty()).then(|| values.iter().map(|x| x / n).sum())
    }
    fn sort_key(&self, values: &[f64]) -> f64 {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

impl Reducer for Min {
    fn rank(&self) -> u16 {
        40
    }
    fn reduce(&self, values: &[f64], _: usize) -> Option<f64> {
        values.iter().copied().reduce(f64::min)
    }
    fn sort_key(&self, values: &[f64]) -> f64 {
        values.iter().copied().fold(f64::INFINITY, f64::min)
    }
}

impl Reducer for Max {
    fn rank(&self) -> u16 {
        50
    }
    fn reduce(&self, values: &[f64], _: usize) -> Option<f64> {
        values.iter().copied().reduce(f64::max)
    }
    fn sort_key(&self, values: &[f64]) -> f64 {
        values.iter().copied().fold(f64::NEG_INFINITY, f64::max)
    }
}

static REDUCERS: LazyLock<Registry<dyn Reducer>> = LazyLock::new(|| {
    let mut r: Registry<dyn Reducer> = Registry::new();
    let all: [Box<dyn Reducer>; 5] = [
        Box::new(Count),
        Box::new(Sum),
        Box::new(Mean),
        Box::new(Min),
        Box::new(Max),
    ];
    for reducer in all {
        let taken = r.register(reducer).is_err();
        debug_assert!(!taken, "two aggregates under one word");
    }
    r
});

/// How rows of a group become one value.
#[derive(Clone, Copy)]
pub struct Aggregate(&'static dyn Reducer);

#[allow(non_upper_case_globals)]
impl Aggregate {
    /// Number of rows.
    pub const Count: Aggregate = Aggregate(&Count);
    /// Sum of the valid numbers.
    pub const Sum: Aggregate = Aggregate(&Sum);
    /// Mean of the valid numbers.
    pub const Mean: Aggregate = Aggregate(&Mean);
    /// Smallest valid number.
    pub const Min: Aggregate = Aggregate(&Min);
    /// Largest valid number.
    pub const Max: Aggregate = Aggregate(&Max);

    /// The name Vega-Lite uses.
    pub fn name(self) -> &'static str {
        self.0.key()
    }

    pub(crate) fn object(self) -> &'static dyn Reducer {
        self.0
    }

    /// The operation a spec names, by its word or an alias.
    pub(crate) fn named(word: &str) -> Option<Self> {
        REDUCERS
            .get(word)
            .or_else(|| REDUCERS.iter().find(|r| r.aliases().contains(&word)))
            .map(Aggregate)
    }

    /// The supported words, for messages.
    pub(crate) fn words() -> String {
        words(&ranked(&REDUCERS, Reducer::rank))
    }
}

crate::variants::handle!(Aggregate);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_constant_is_found_by_its_word_and_the_list_keeps_its_order() {
        for a in [
            Aggregate::Count,
            Aggregate::Sum,
            Aggregate::Mean,
            Aggregate::Min,
            Aggregate::Max,
        ] {
            assert_eq!(Aggregate::named(a.name()), Some(a));
        }
        assert_eq!(Aggregate::words(), "count, sum, mean, min, max");
        assert_eq!(Aggregate::named("average"), Some(Aggregate::Mean));
        assert_eq!(format!("{:?}", Some(Aggregate::Count)), "Some(Count)");
        let l = Labels::default();
        assert_eq!(Aggregate::Sum.object().title("v", &l), "Sum of v");
        assert_eq!(Aggregate::Count.object().title("v", &l), "Count of Records");
    }
}
