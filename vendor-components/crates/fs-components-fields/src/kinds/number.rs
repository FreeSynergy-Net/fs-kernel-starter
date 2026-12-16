//! Whole numbers: `integer` (signed, 64 bit) and `whole` (from 0 up), typed into a number field.
//!
//! Pattern: Strategy (two [`BasicField`] implementations over one rule). The rule is the one of `fs-types` (`Integer`, `Whole`:
//! optional sign, ASCII digits, the range of `i64` / `u64`); the joined form is its canonical decimal text (no `+`, no leading
//! zeros, no `-0`). The input is a text field that takes digits and steps with the arrow keys (`Entry::Number`).

use fs_components_styles::Glyph;
use fs_types::{BasicValue, Integer as Signed, TypeProblem, Whole as Unsigned};

use crate::count::{Counting, Steps};
use crate::field::{BasicField, Entry, Segment, is_blank};
use crate::problem::Problem;

/// The signed whole number type.
#[derive(Debug, Clone, Copy)]
pub struct Integer;

/// The whole number type from 0 up.
#[derive(Debug, Clone, Copy)]
pub struct Whole;

const SEGMENTS: [Segment; 1] = [Segment {
    key: "number",
    weight: 1,
    required: true,
}];

fn problem_of(e: TypeProblem) -> Problem {
    match e {
        TypeProblem::OutOfRange => Problem::OutOfRange,
        _ => Problem::NotANumber,
    }
}

fn join_with<T: BasicValue>(parts: &[String]) -> String {
    let Some(text) = parts.first() else {
        return String::new();
    };
    T::parse(text).map_or_else(|_| text.trim().to_owned(), |v| v.canonical())
}

impl BasicField for Integer {
    fn key(&self) -> &'static str {
        "integer"
    }

    fn glyph(&self) -> Glyph {
        Glyph::Sort
    }

    fn segments(&self) -> &'static [Segment] {
        &SEGMENTS
    }

    fn entry(&self) -> Entry {
        Entry::Number { signed: true }
    }

    fn counting(&self) -> Option<&'static dyn Counting> {
        Some(&WholeSteps { signed: true })
    }

    fn problem(&self, parts: &[String]) -> Option<Problem> {
        if is_blank(parts) {
            return None;
        }
        Signed::parse(&parts[0]).err().map(problem_of)
    }

    fn split(&self, text: &str) -> Vec<String> {
        vec![join_with::<Signed>(&[text.to_owned()])]
    }

    fn join(&self, parts: &[String]) -> String {
        join_with::<Signed>(parts)
    }

    fn compact(&self, parts: &[String]) -> String {
        self.join(parts)
    }
}

impl BasicField for Whole {
    fn key(&self) -> &'static str {
        "whole"
    }

    fn glyph(&self) -> Glyph {
        Glyph::Sort
    }

    fn segments(&self) -> &'static [Segment] {
        &SEGMENTS
    }

    fn entry(&self) -> Entry {
        Entry::Number { signed: false }
    }

    fn counting(&self) -> Option<&'static dyn Counting> {
        Some(&WholeSteps { signed: false })
    }

    fn problem(&self, parts: &[String]) -> Option<Problem> {
        if is_blank(parts) {
            return None;
        }
        Unsigned::parse(&parts[0]).err().map(problem_of)
    }

    fn split(&self, text: &str) -> Vec<String> {
        vec![join_with::<Unsigned>(&[text.to_owned()])]
    }

    fn join(&self, parts: &[String]) -> String {
        join_with::<Unsigned>(parts)
    }

    fn compact(&self, parts: &[String]) -> String {
        self.join(parts)
    }
}

/// Pattern: Strategy – counting whole numbers in 64 bit, without a float in between.
struct WholeSteps {
    signed: bool,
}

impl Counting for WholeSteps {
    fn stepped(&self, text: &str, delta: i32, steps: &Steps) -> Option<String> {
        let now: i128 = if text.trim().is_empty() {
            0
        } else if self.signed {
            i128::from(Signed::parse(text).ok()?.get())
        } else {
            i128::from(Unsigned::parse(text).ok()?.get())
        };
        let (mut low, mut high) = if self.signed {
            (i128::from(i64::MIN), i128::from(i64::MAX))
        } else {
            (0, i128::from(u64::MAX))
        };
        // `as` saturates: an end beyond 128 bit stays an end
        if let Some(min) = steps.min {
            low = low.max(min.ceil() as i128);
        }
        if let Some(max) = steps.max {
            high = high.min(max.floor() as i128);
        }
        if low > high {
            return None;
        }
        let stride = steps.step.map_or(1, |s| (s.round() as i128).max(1));
        let by = stride.saturating_mul(i128::from(delta));
        Some(now.saturating_add(by).clamp(low, high).to_string())
    }
}

/// `text` moved by `delta` steps of 1 with no declared ends: from nothing the step starts at 0; `whole` never goes below 0; the
/// end of the range stays (never wraps). `None`: `text` is not a number of this type.
pub fn stepped(signed: bool, text: &str, delta: i32) -> Option<String> {
    WholeSteps { signed }.stepped(text, delta, &Steps::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(t: &str) -> Vec<String> {
        vec![t.to_owned()]
    }

    #[test]
    fn the_canonical_form_has_no_plus_zeros_or_negative_zero() {
        assert_eq!(Integer.join(&p("+007")), "7");
        assert_eq!(Integer.join(&p("-0")), "0");
        assert_eq!(Integer.join(&p(" -12 ")), "-12");
        assert_eq!(Whole.join(&p("0042")), "42");
        assert_eq!(Integer.join(&p("")), "");
    }

    #[test]
    fn problems_name_the_reason() {
        assert_eq!(Integer.problem(&p("12a")), Some(Problem::NotANumber));
        assert_eq!(Integer.problem(&p("-")), Some(Problem::NotANumber));
        assert_eq!(
            Integer.problem(&p("9223372036854775808")),
            Some(Problem::OutOfRange)
        );
        assert_eq!(Integer.problem(&p("-9223372036854775808")), None);
        assert_eq!(Whole.problem(&p("-1")), Some(Problem::OutOfRange));
        assert_eq!(Whole.problem(&p("-0")), None);
        assert_eq!(Whole.problem(&p("")), None);
    }

    #[test]
    fn stepping_starts_at_zero_and_stays_in_the_range() {
        assert_eq!(stepped(true, "", -1).as_deref(), Some("-1"));
        assert_eq!(stepped(false, "", -1).as_deref(), Some("0"));
        assert_eq!(stepped(false, "0", -1).as_deref(), Some("0"));
        assert_eq!(stepped(true, "41", 1).as_deref(), Some("42"));
        assert_eq!(
            stepped(true, "9223372036854775807", 1).as_deref(),
            Some("9223372036854775807")
        );
        assert_eq!(stepped(true, "x", 1), None);
    }

    #[test]
    fn the_declared_ends_and_the_step_hold() {
        let w = WholeSteps { signed: true };
        let priority = Steps::new(Some(0.0), Some(9.0), None);
        assert_eq!(w.stepped("9", 1, &priority).as_deref(), Some("9"));
        assert_eq!(w.stepped("0", -1, &priority).as_deref(), Some("0"));
        assert_eq!(w.stepped("12", -1, &priority).as_deref(), Some("9"));
        let fives = Steps::new(None, None, Some(5.0));
        assert_eq!(w.stepped("7", 1, &fives).as_deref(), Some("12"));
        assert_eq!(w.stepped("7", -2, &fives).as_deref(), Some("-3"));
    }
}
