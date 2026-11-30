//! Tests of the start order (`order.rs`): need before needer, names where nothing forces an order, cycle, missing and too old modules, the field as the modules write it.
//!
//! Pattern: Specification tests over a pure function (no folders, no services).

use super::*;

fn v(t: &str) -> Version {
    version(t).unwrap()
}

fn need(module: &str, required: bool, at_least: Option<&str>) -> Need {
    Need {
        module: module.to_owned(),
        required,
        at_least: at_least.map(v),
    }
}

fn module(name: &str, have: &str, needs: Vec<Need>) -> Planned {
    Planned {
        name: name.to_owned(),
        version: v(have),
        needs: Ok(needs),
    }
}

fn names(order: &Order) -> Vec<&str> {
    order.sequence.iter().map(String::as_str).collect()
}

#[test]
fn a_module_comes_after_the_module_it_needs_not_in_the_order_of_the_names() {
    let order = plan(&[
        module("event", "0.0.1", vec![need("person", true, Some("0.0.3"))]),
        module("person", "0.0.3", vec![]),
    ]);
    assert_eq!(names(&order), ["person", "event"]);
    assert!(order.findings.is_empty(), "{:?}", order.findings);
}

#[test]
fn modules_that_need_nothing_stay_in_the_order_of_their_names_on_every_run() {
    let items = [
        module("tasks", "0.0.1", vec![]),
        module("groups", "0.0.1", vec![]),
        module("person", "0.0.1", vec![]),
    ];
    assert_eq!(names(&plan(&items)), ["groups", "person", "tasks"]);
    let mut back = items.to_vec();
    back.reverse();
    assert_eq!(names(&plan(&back)), ["groups", "person", "tasks"]);
}

#[test]
fn several_needs_and_a_chain_are_met_and_the_rest_stays_alphabetical() {
    let order = plan(&[
        module(
            "a",
            "0.0.1",
            vec![need("z", true, None), need("m", true, None)],
        ),
        module("b", "0.0.1", vec![]),
        module("m", "0.0.1", vec![need("z", true, None)]),
        module("z", "0.0.1", vec![]),
    ]);
    assert_eq!(names(&order), ["z", "m", "a", "b"]);
}

#[test]
fn a_cycle_is_a_red_finding_with_the_modules_named() {
    let order = plan(&[
        module("a", "0.0.1", vec![need("b", true, None)]),
        module("b", "0.0.1", vec![need("a", true, None)]),
        module("c", "0.0.1", vec![]),
    ]);
    assert_eq!(
        order.findings,
        [Finding::Cycle(vec!["a".into(), "b".into()])]
    );
    assert!(order.findings[0].is_red());
    assert_eq!(
        order.findings[0].line(),
        "module-requires-cycle modules=\"a,b\""
    );
    assert_eq!(names(&order), ["a", "b", "c"]);
}

#[test]
fn a_module_that_needs_itself_is_a_cycle() {
    let order = plan(&[module("a", "0.0.1", vec![need("a", true, None)])]);
    assert_eq!(order.findings, [Finding::Cycle(vec!["a".into()])]);
}

#[test]
fn a_required_module_that_is_not_installed_is_said_red_and_an_optional_one_yellow() {
    let order = plan(&[module(
        "event",
        "0.0.1",
        vec![need("person", true, None), need("maps", false, None)],
    )]);
    assert_eq!(names(&order), ["event"]);
    assert_eq!(order.findings.len(), 2);
    let line = |f: &Finding| (f.is_red(), f.line());
    assert!(order.findings.iter().map(line).any(|l| l
        == (
            true,
            "module-requires-missing module=event needs=person required=true".to_owned()
        )));
    assert!(order.findings.iter().map(line).any(|l| l
        == (
            false,
            "module-requires-missing module=event needs=maps required=false".to_owned()
        )));
}

#[test]
fn an_installed_module_below_at_least_is_red() {
    let order = plan(&[
        module("event", "0.0.1", vec![need("person", true, Some("0.0.3"))]),
        module("person", "0.0.2", vec![]),
    ]);
    assert_eq!(names(&order), ["person", "event"]);
    assert_eq!(
        order.findings[0].line(),
        "module-requires-too-old module=event needs=person have=0.0.2 at_least=0.0.3"
    );
}

#[test]
fn a_requires_that_cannot_be_read_is_a_finding_not_a_skip() {
    let items = [Planned {
        name: "event".into(),
        version: v("0.0.1"),
        needs: Err("requires-module".into()),
    }];
    let order = plan(&items);
    assert_eq!(names(&order), ["event"]);
    assert_eq!(
        order.findings[0].line(),
        "module-requires-unreadable module=event why=\"requires-module\""
    );
}

#[test]
fn the_field_requires_is_read_as_the_modules_write_it() {
    let text = r#"{"module":"event","requires":[{"module":"person","required":true,"at_least":"0.0.3"},{"module":"maps","required":false}]}"#;
    assert_eq!(
        parse_needs(text).unwrap(),
        [
            need("person", true, Some("0.0.3")),
            need("maps", false, None)
        ]
    );
    assert_eq!(parse_needs(r#"{"module":"x"}"#).unwrap(), []);
    assert_eq!(
        parse_needs(r#"{"requires":[{"required":true}]}"#),
        Err("requires-module")
    );
    assert_eq!(
        parse_needs(r#"{"requires":[{"module":"p","at_least":"0.3"}]}"#),
        Err("requires-at-least")
    );
    assert_eq!(parse_needs(r#"{"requires":5}"#), Err("requires"));
    assert_eq!(parse_needs("{"), Err("json"));
}
