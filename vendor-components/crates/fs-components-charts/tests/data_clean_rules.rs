//! The two drop rules of the data stage, pinned for all four channels: what is left out whatever the mark is (a colour or a
//! category that cannot be read) and what only breaks a line or an area (a position or angle with no number).

use fs_components_charts::data::{Invalid, IssueKind, Prepared, prepare};
use fs_components_charts::spec::parse;

fn run(mark: &str, enc: &str, rows: &str) -> Prepared {
    let spec = parse(&format!(
        r#"{{"data":{{"values":{rows}}},"mark":"{mark}","encoding":{{{enc}}}}}"#
    ))
    .unwrap();
    prepare(&spec).unwrap()
}

/// `(source rows kept, dropped, broken)`.
fn outcome(p: &Prepared) -> (Vec<usize>, usize, usize) {
    (
        p.data.iter().map(|d| d.row).collect(),
        p.report.dropped,
        p.report.broken,
    )
}

const COLOR: &str = r#","color":{"field":"c","type":"nominal"}"#;

/// Rows: good, x unreadable, x null, y null, colour unreadable, colour null, all three missing a number.
const ROWS: &str = r#"[{"x":1,"y":1,"c":"a"},{"x":{},"y":1,"c":"a"},{"x":null,"y":1,"c":"a"},
    {"x":1,"y":null,"c":"a"},{"x":1,"y":1,"c":{}},{"x":1,"y":1,"c":null},{"x":null,"y":null,"c":"a"}]"#;

#[test]
fn a_nominal_x_and_the_colour_drop_what_cannot_be_read_and_keep_null() {
    let enc = format!(
        r#""x":{{"field":"x","type":"nominal"}},"y":{{"field":"y","type":"quantitative"}}{COLOR}"#
    );
    // not a path: a missing number is left out too
    assert_eq!(
        outcome(&run("bar", &enc, ROWS)),
        (vec![0, 2, 5], 4, 0),
        "bar"
    );
    // a path: a missing number breaks it, an unreadable category or colour is still left out
    assert_eq!(
        outcome(&run("line", &enc, ROWS)),
        (vec![0, 2, 3, 5, 6], 2, 2),
        "line"
    );
}

#[test]
fn a_nominal_y_follows_the_same_rule_as_a_nominal_x() {
    let enc = format!(
        r#""y":{{"field":"x","type":"nominal"}},"x":{{"field":"y","type":"quantitative"}}{COLOR}"#
    );
    assert_eq!(outcome(&run("bar", &enc, ROWS)), (vec![0, 2, 5], 4, 0));
}

#[test]
fn a_quantitative_x_is_a_position_dropped_or_broken_by_the_mark() {
    let enc = format!(
        r#""x":{{"field":"x","type":"quantitative"}},"y":{{"field":"y","type":"quantitative"}}{COLOR}"#
    );
    assert_eq!(outcome(&run("point", &enc, ROWS)), (vec![0, 5], 5, 0));
    assert_eq!(
        outcome(&run("area", &enc, ROWS)),
        (vec![0, 1, 2, 3, 5, 6], 1, 4)
    );
}

#[test]
fn an_arc_drops_a_missing_or_negative_angle_and_an_unreadable_colour() {
    let enc = format!(r#""theta":{{"field":"t","type":"quantitative"}}{COLOR}"#);
    let rows = r#"[{"t":1,"c":"a"},{"t":-1,"c":"a"},{"t":null,"c":"a"},{"t":"x","c":"a"},{"t":1,"c":{}},{"t":1,"c":null}]"#;
    let p = run("arc", &enc, rows);
    assert_eq!(outcome(&p), (vec![0, 5], 4, 0));
    let negative = p
        .report
        .issues
        .iter()
        .find(|i| i.kind == IssueKind::Invalid(Invalid::Negative))
        .unwrap();
    assert_eq!((negative.field.as_str(), negative.count), ("t", 1));
}

#[test]
fn only_theta_refuses_a_negative_number() {
    let enc = r#""x":{"field":"x","type":"quantitative"},"y":{"field":"y","type":"quantitative"}"#;
    let p = run("point", enc, r#"[{"x":-1,"y":-2}]"#);
    assert_eq!(outcome(&p), (vec![0], 0, 0));
    assert!(p.report.is_clean());
}

#[test]
fn an_overflow_is_noted_and_then_dropped_or_broken_like_any_missing_number() {
    let enc = r#""x":{"field":"x","type":"quantitative"},"y":{"field":"y","type":"quantitative","aggregate":"sum"}"#;
    let rows = r#"[{"x":1,"y":1e308},{"x":1,"y":1e308},{"x":2,"y":1}]"#;
    for (mark, expected) in [("point", (vec![2], 1, 0)), ("line", (vec![0, 2], 0, 1))] {
        let p = run(mark, enc, rows);
        assert_eq!(outcome(&p), expected, "{mark}");
        assert!(
            p.report
                .issues
                .iter()
                .any(|i| i.field == "y" && i.kind == IssueKind::Invalid(Invalid::Overflow)),
            "{mark}"
        );
    }
}
