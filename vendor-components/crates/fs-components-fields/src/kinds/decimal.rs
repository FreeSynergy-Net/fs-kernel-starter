//! A number that may have a fraction (a command parameter of type `number`).
//!
//! Pattern: Strategy – a [`BasicField`] and its [`Counting`]. It is not in the registry [`crate::Kind`]: `fs-types` has no basic
//! type for it, so only a caller that knows its field is such a number asks for it ([`crate::FieldInput::number`]).

use fs_components_styles::Glyph;

use crate::count::{Counting, Steps};
use crate::field::{BasicField, Entry, Segment, is_blank};
use crate::problem::Problem;

/// The number type with a fraction.
#[derive(Debug, Clone, Copy)]
pub struct Decimal;

const SEGMENTS: [Segment; 1] = [Segment {
    key: "number",
    weight: 1,
    required: true,
}];

/// An optional sign, ASCII digits and at most one point: no exponent, no `inf`, no `nan`.
fn read(text: &str) -> Option<f64> {
    let text = text.trim();
    let bare = text.strip_prefix(['+', '-']).unwrap_or(text);
    if !bare.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    text.parse().ok().filter(|n: &f64| n.is_finite())
}

/// How many digits stand behind the point of `text`.
fn places(text: &str) -> usize {
    text.trim().split_once('.').map_or(0, |(_, f)| f.len())
}

impl BasicField for Decimal {
    fn key(&self) -> &'static str {
        "number"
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
        Some(&Decimal)
    }

    fn problem(&self, parts: &[String]) -> Option<Problem> {
        if is_blank(parts) {
            return None;
        }
        read(&parts[0]).is_none().then_some(Problem::NotANumber)
    }

    fn split(&self, text: &str) -> Vec<String> {
        vec![text.trim().to_owned()]
    }

    fn join(&self, parts: &[String]) -> String {
        parts.first().map_or("", |p| p.trim()).to_owned()
    }

    fn compact(&self, parts: &[String]) -> String {
        self.join(parts)
    }
}

impl Counting for Decimal {
    fn stepped(&self, text: &str, delta: i32, steps: &Steps) -> Option<String> {
        let now = if text.trim().is_empty() {
            0.0
        } else {
            read(text)?
        };
        let stride = steps.step.filter(|s| *s > 0.0).unwrap_or(1.0);
        let low = steps.min.unwrap_or(f64::MIN);
        let high = steps.max.unwrap_or(f64::MAX);
        if low > high {
            return None;
        }
        let next = (now + f64::from(delta) * stride).clamp(low, high);
        // as many places as went in (typed, step, ends): 0.1 + 0.2 reads 0.3, not 0.30000000000000004
        let digits = [Some(stride), steps.min, steps.max]
            .into_iter()
            .flatten()
            .map(|n| places(&n.to_string()))
            .fold(places(text), usize::max);
        let mut out = format!("{next:.digits$}");
        if out.contains('.') {
            let len = out.trim_end_matches('0').trim_end_matches('.').len();
            out.truncate(len);
        }
        Some(if out == "-0" { "0".to_owned() } else { out })
    }

    fn fraction(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up(text: &str, steps: Steps) -> Option<String> {
        Decimal.stepped(text, 1, &steps)
    }

    #[test]
    fn only_plain_decimals_are_numbers() {
        for good in ["0", "-2.5", "+3", " 7 ", ".5"] {
            assert_eq!(Decimal.problem(&[good.to_owned()]), None, "{good}");
        }
        for bad in ["2,5", "1e5", "inf", "nan", "1.2.3", "-"] {
            assert_eq!(
                Decimal.problem(&[bad.to_owned()]),
                Some(Problem::NotANumber),
                "{bad}"
            );
        }
    }

    #[test]
    fn steps_keep_the_places_and_the_declared_ends() {
        let tenth = Steps::new(Some(0.0), Some(1.0), Some(0.1));
        assert_eq!(up("0.2", tenth).as_deref(), Some("0.3"));
        assert_eq!(up("0.95", tenth).as_deref(), Some("1"));
        assert_eq!(Decimal.stepped("0", -1, &tenth).as_deref(), Some("0"));
        assert_eq!(up("2.5", Steps::default()).as_deref(), Some("3.5"));
        assert_eq!(
            up("", Steps::new(Some(5.0), None, None)).as_deref(),
            Some("5")
        );
        assert_eq!(up("x", Steps::default()), None);
        assert_eq!(up("1", Steps::new(Some(9.0), Some(0.0), None)), None);
    }
}
