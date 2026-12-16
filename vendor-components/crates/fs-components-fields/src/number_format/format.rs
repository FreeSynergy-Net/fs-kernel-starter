//! The number format of one language: the edge between the text a person types and reads and the exact [`Decimal`].
//!
//! Pattern: Value object (+ Parse, don't validate) – the decimal separator and the grouping separator are data of the language
//! profile ([`super::NumberFormatSource`]); the value behind the text is always the exact `fs_types::Decimal`, only the text
//! changes.
//!
//! The rule for input (fail closed, never guessed):
//! 1. blank text is "nothing typed";
//! 2. an optional sign, digits and at most one decimal separator OF THIS FORMAT are a number;
//! 3. a grouping separator of this format, or a `.` or `,` that is not this format's decimal separator, makes the text
//!    ambiguous (`1.5` in German could be one and a half or a grouped 15): it is refused with [`Problem::AmbiguousNumber`], no
//!    guess is made and no grouping is ever dropped;
//! 4. anything else that is not a digit is [`Problem::NotANumber`].
//!
//! Output is never grouped, so what is shown can be typed back unchanged.

use fs_types::{Decimal, TypeProblem};

use crate::Problem;

/// The separators of one language for numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NumberFormat {
    decimal: char,
    grouping: Option<char>,
}

/// The canonical text form of a decimal (xsd:decimal, a fact of the standard): what `Decimal::parse` reads and prints.
const CANONICAL_POINT: char = '.';

impl NumberFormat {
    /// A format with these separators (the source of the language profile builds it).
    pub const fn new(decimal: char, grouping: Option<char>) -> Self {
        Self { decimal, grouping }
    }

    /// The canonical form itself (`.` and no grouping): the fallback when no profile says more.
    pub const fn canonical_form() -> Self {
        Self::new(CANONICAL_POINT, None)
    }

    /// The decimal separator.
    pub const fn decimal_separator(&self) -> char {
        self.decimal
    }

    /// The grouping separator, if the language has one.
    pub const fn grouping_separator(&self) -> Option<char> {
        self.grouping
    }

    /// Whether `c` is the grouping separator or one of its look-alikes: any space (NBSP, U+202F, thin space) where the language
    /// groups with a space, either apostrophe where it groups with one.
    fn is_grouping(self, c: char) -> bool {
        let Some(group) = self.grouping else {
            return false;
        };
        c == group
            || (c.is_whitespace() && group.is_whitespace())
            || (matches!(c, '\'' | '\u{2019}') && matches!(group, '\'' | '\u{2019}'))
    }

    /// The typed text as canonical text (`1,5` of German becomes `1.5`); blank stays blank.
    ///
    /// # Errors
    /// [`Problem::AmbiguousNumber`] and [`Problem::NotANumber`] as the module rule says, [`Problem::OutOfRange`] for a number
    /// the exact decimal cannot hold.
    pub fn canonical(&self, typed: &str) -> Result<String, Problem> {
        let typed = typed.trim();
        if typed.is_empty() {
            return Ok(String::new());
        }
        let mut out = String::with_capacity(typed.len());
        for c in typed.chars() {
            if c == self.decimal {
                out.push(CANONICAL_POINT);
            } else if self.is_grouping(c) || c == '.' || c == ',' {
                return Err(Problem::AmbiguousNumber);
            } else {
                out.push(c);
            }
        }
        match Decimal::parse(&out) {
            Ok(_) => Ok(out),
            Err(TypeProblem::OutOfRange) => Err(Problem::OutOfRange),
            Err(_) => Err(Problem::NotANumber),
        }
    }

    /// The typed text as the exact decimal; `Ok(None)` while nothing is typed.
    ///
    /// # Errors
    /// The same as [`NumberFormat::canonical`].
    pub fn parse(&self, typed: &str) -> Result<Option<Decimal>, Problem> {
        let canonical = self.canonical(typed)?;
        if canonical.is_empty() {
            return Ok(None);
        }
        Decimal::parse(&canonical)
            .map(Some)
            .map_err(|_| Problem::NotANumber)
    }

    /// Canonical text written in this format (`1.5` becomes `1,5` in German); only the separator changes.
    pub fn local(&self, canonical: &str) -> String {
        canonical.replace(CANONICAL_POINT, &self.decimal.to_string())
    }

    /// The decimal as a person of this language reads it.
    pub fn show(&self, value: &Decimal) -> String {
        self.local(&value.to_string())
    }
}

impl Default for NumberFormat {
    fn default() -> Self {
        Self::canonical_form()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DE: NumberFormat = NumberFormat::new(',', Some('.'));
    const EN: NumberFormat = NumberFormat::new('.', Some(','));

    #[test]
    fn each_profile_reads_and_shows_its_own_separator() {
        let one_and_half = Decimal::parse("1.5").unwrap();
        assert_eq!(DE.parse("1,5"), Ok(Some(one_and_half)));
        assert_eq!(EN.parse("1.5"), Ok(Some(one_and_half)));
        assert_eq!(DE.show(&one_and_half), "1,5");
        assert_eq!(EN.show(&one_and_half), "1.5");
        assert_eq!(DE.parse("-,5").unwrap().unwrap().to_string(), "-0.5");
        assert_eq!(DE.parse("  "), Ok(None));
    }

    #[test]
    fn the_other_separator_is_ambiguous_never_guessed() {
        for typed in ["1.5", "1.234,5", "1.234"] {
            assert_eq!(DE.parse(typed), Err(Problem::AmbiguousNumber), "{typed}");
        }
        assert_eq!(EN.parse("1,5"), Err(Problem::AmbiguousNumber));
        let no_group = NumberFormat::new(',', None);
        assert_eq!(no_group.parse("1.5"), Err(Problem::AmbiguousNumber));
    }

    #[test]
    fn space_and_apostrophe_groupings_and_their_look_alikes_are_ambiguous() {
        let fr = NumberFormat::new(',', Some('\u{202f}'));
        for typed in ["1\u{202f}234,5", "1\u{a0}234,5", "1 234,5"] {
            assert_eq!(fr.parse(typed), Err(Problem::AmbiguousNumber), "{typed}");
        }
        let ch = NumberFormat::new('.', Some('\u{2019}'));
        assert_eq!(ch.parse("1'234.5"), Err(Problem::AmbiguousNumber));
        assert_eq!(ch.parse("1.5"), Ok(Some(Decimal::parse("1.5").unwrap())));
    }

    #[test]
    fn other_text_is_not_a_number() {
        for typed in ["1e5", "inf", "x", "-", "1,2,", "1,,5", "1,5,5"] {
            assert!(DE.parse(typed).is_err(), "{typed}");
        }
        assert_eq!(DE.parse("abc"), Err(Problem::NotANumber));
        assert_eq!(DE.parse("-"), Err(Problem::NotANumber));
    }
}
