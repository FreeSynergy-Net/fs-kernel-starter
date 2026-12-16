//! The three looks of a reference, on a value, a row and a lane head: the key is never part of what is drawn.
//!
//! Mutants (each must turn a test red): `FieldValue::shown` or `mark` gives the text of a reference; `HeadRow::shown` gives the
//! key of a referring head; `plain` hands out the key of a reference.
//!
//! Pattern: none (tests).

use super::{Monogram, ReasonWord, Referent};
use crate::form_read::{FieldValue, FormRow, HeadRow};

const ID: &str = "id-must-not-show";

fn say(key: &str) -> String {
    match key {
        "ref-gone" => "deleted".to_owned(),
        other => other.to_owned(),
    }
}

fn looks() -> [(Referent, &'static str, &'static str); 3] {
    let gone = ReasonWord::parse("ref-gone").expect("a word id");
    [
        (Referent::named("Ada Lovelace"), "Ada Lovelace", "AL"),
        (Referent::Waiting, "…", "?"),
        (Referent::Withheld(gone), "deleted", "?"),
    ]
}

#[test]
fn a_reference_is_drawn_by_its_look_and_keeps_the_id_as_key() {
    for (referent, text, mark) in looks() {
        let value = FieldValue::new("assignee", ID).referring(referent.clone());
        assert_eq!(value.shown(&say).as_str(), text);
        assert_eq!(value.mark(&say).as_str(), mark);
        assert_eq!(value.key(), ID);
        assert_eq!(value.plain(), None);
        assert_eq!(value.drawing_block("field-reference"), "field-text");
        let row = FormRow::of("k", &[("assignee", ID), ("label", ID)])
            .referring("assignee", &referent)
            .referring("label", &referent);
        assert_eq!(row.first_shown("assignee", &say).unwrap().as_str(), text);
        assert_eq!(row.label_in("label", &say), text);
        assert_eq!(row.field_shown("assignee", "assignee", &say).len(), 1);
        assert_eq!(row.plain("assignee"), None);
        assert_eq!(row.get("assignee"), Some(ID), "the key stays for matching");
        let head = HeadRow::new(ID, ID).referring(referent);
        assert_eq!(head.shown(&say).as_str(), text);
    }
}

#[test]
fn a_plain_value_is_its_own_text() {
    let value = FieldValue::new("title", "Write the spec");
    assert_eq!(value.shown(&say).as_str(), "Write the spec");
    assert_eq!(value.plain(), Some("Write the spec"));
    assert_eq!(value.drawing_block("field-date"), "field-date");
    assert_eq!(value.mark(&say), Monogram::of_name("Write the spec"));
    assert_eq!(HeadRow::new("a", "").shown(&say).as_str(), "a");
    assert_eq!(HeadRow::new("a", "Alpha").shown(&say).as_str(), "Alpha");
    assert_eq!(FormRow::of("k", &[]).label_in("label", &say), "k");
}

#[test]
fn an_address_is_no_reason_word() {
    assert_eq!(ReasonWord::parse("urn:x:a"), None);
    assert_eq!(ReasonWord::parse("https://x/a"), None);
    assert_eq!(ReasonWord::parse(""), None);
    assert!(ReasonWord::parse("host-notice-data-unreachable").is_some());
}
