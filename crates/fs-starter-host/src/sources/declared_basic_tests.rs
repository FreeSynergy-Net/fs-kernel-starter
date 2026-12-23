//! The field type words of `forms.json` are the words of the contract (`Basic::name`), every one of them.
//!
//! Pattern: Conformance test (every value of the contract's enum is put to the reader).

use fs_forms_bind::Basic;

use super::basic;

/// The next field type of the contract. Exhaustive on purpose: a new `Basic` does not compile until it has its place here.
fn next(of: Basic) -> Option<Basic> {
    Some(match of {
        Basic::Text => Basic::Email,
        Basic::Email => Basic::Phone,
        Basic::Phone => Basic::Number,
        Basic::Number => Basic::Bool,
        Basic::Bool => Basic::Date,
        Basic::Date => Basic::DateTime,
        Basic::DateTime => Basic::Choice,
        Basic::Choice => Basic::Reference,
        Basic::Reference => Basic::Keywords,
        Basic::Keywords => Basic::Link,
        Basic::Link => Basic::Image,
        Basic::Image => Basic::MultilineText,
        Basic::MultilineText => Basic::Whole,
        Basic::Whole => Basic::Duration,
        Basic::Duration => Basic::Measure,
        Basic::Measure => Basic::Unknown,
        Basic::Unknown => return None,
    })
}

#[test]
fn every_field_type_word_of_the_contract_is_read_and_unknown_is_not() {
    let refused: Vec<_> = std::iter::successors(Some(Basic::Text), |b| next(*b))
        .filter(|b| *b != Basic::Unknown && basic(b.name()) != Some(*b))
        .map(Basic::name)
        .collect();
    assert!(
        refused.is_empty(),
        "words of the contract refused: {refused:?}"
    );
    assert_eq!(basic(Basic::Unknown.name()), None);
}
