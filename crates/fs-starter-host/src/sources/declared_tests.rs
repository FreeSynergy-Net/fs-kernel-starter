//! Tests of the reader of `forms.json`: a form with its map and basic types, a form with an unknown field type left out while the others stay, every other flaw named.
//!
//! Pattern: none - tests of one reader.

use super::*;

const GOOD: &str = r#"[{"name":"tree","version":"1.0","type":"Group",
    "map":{"nodes":"Group","label":["name"]},"fields":{"name":"text","mine":"bool"}}]"#;

#[test]
fn a_form_is_read_with_its_map_and_its_basic_types() {
    let forms = parse(GOOD).unwrap();
    assert_eq!(forms[0].form.name, "tree");
    assert_eq!((forms[0].form.major, forms[0].form.minor), (1, 0));
    assert!(
        forms[0]
            .map
            .contains(&("label".to_owned(), vec!["name".to_owned()]))
    );
    assert!(forms[0].fields.contains(&("mine".to_owned(), Basic::Bool)));
}

#[test]
fn a_form_with_an_unknown_field_type_is_left_out_and_the_others_stay() {
    let text = r#"[
        {"name":"new","version":"1.0","map":{},"fields":{"a":"blob"}},
        {"name":"old","version":"1.0","map":{},"fields":{"a":"text"}}]"#;
    let forms = parse(text).unwrap();
    assert_eq!(forms.len(), 1);
    assert_eq!(forms[0].form.name, "old");
    // every other flaw of a later form still refuses the whole file
    let flawed = r#"[{"name":"ok","version":"1.0","map":{},"fields":{}},{"name":"t","version":"x","map":{},"fields":{}}]"#;
    assert_eq!(parse(flawed), Err("version"));
}

#[test]
fn every_flaw_is_named_not_skipped() {
    for (text, cause) in [
        ("{", "json"),
        ("{}", "list"),
        (r#"[{"version":"1.0","map":{},"fields":{}}]"#, "name"),
        (
            r#"[{"name":"t","version":"x","map":{},"fields":{}}]"#,
            "version",
        ),
        (
            r#"[{"name":"t","version":"1.0","map":[],"fields":{}}]"#,
            "map",
        ),
        (
            r#"[{"name":"t","version":"1.0","map":{"a":3},"fields":{}}]"#,
            "map",
        ),
        (r#"[{"name":"t","version":"1.0","map":{}}]"#, "fields"),
    ] {
        assert_eq!(parse(text), Err(cause), "{text}");
    }
}

#[test]
fn a_word_of_a_module_is_shown_escaped_and_short() {
    assert_eq!(super::shown("a\nb"), "\"a\\nb\"");
    assert!(super::shown(&"x".repeat(500)).len() <= 66);
}

#[test]
fn an_unknown_word_does_not_hide_a_structural_flaw_of_the_same_form() {
    let bad_value = r#"[{"name":"t","version":"1.0","map":{},"fields":{"a":"blob","b":1}}]"#;
    assert_eq!(super::parse(bad_value), Err("fields"));
    let bad_type = r#"[{"name":"t","version":"1.0","map":{},"fields":{"a":"blob"},"type":5}]"#;
    assert_eq!(super::parse(bad_type), Err("type"));
}
