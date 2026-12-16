//! The components of a `Measure` field: the unit list behind one trait, the amount and the unit read ONCE into a `Measure`, a
//! preferred unit that only starts a new value, the unit word through `Say` (else the code), the problems, and the drawn input.
//!
//! Tests: model tests over `MeasureInput::measure` and `unit_label`; the input built offscreen like `tests/choice.rs`.
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod common;

use std::sync::{Arc, Mutex};

use common::{layout, serial};
use fs_components_fields::{
    KeysAsText, Look, MeasureInput, Problem, Say, UnitList, UnitSource, measure_text, unit_label,
};
use fs_components_styles::StyleId;
use fs_types::{Decimal, Measure, UnitRef};

fn eur() -> UnitRef {
    UnitRef::currency("EUR").unwrap()
}
fn usd() -> UnitRef {
    UnitRef::currency("USD").unwrap()
}
fn kg() -> UnitRef {
    UnitRef::ece("KGM").unwrap()
}

fn money() -> Arc<dyn UnitSource> {
    Arc::new(UnitList::new(vec![eur(), usd()]).preferring(&usd()))
}

fn input(units: Arc<dyn UnitSource>) -> MeasureInput {
    MeasureInput::new(
        Look::new(StyleId::Admin, false),
        Arc::new(KeysAsText),
        units,
    )
}

fn amount(text: &str, unit: UnitRef) -> Measure {
    Measure::new(Decimal::parse(text).unwrap(), unit)
}

#[test]
fn the_list_offers_its_units_and_a_preferred_one_only_from_the_list() {
    let list = UnitList::new(vec![eur(), usd()]);
    assert_eq!(list.units(), [eur(), usd()]);
    assert!(list.offers(&eur()) && !list.offers(&kg()));
    assert_eq!(list.preferred(), None);
    assert_eq!(list.clone().preferring(&usd()).preferred(), Some(usd()));
    assert_eq!(
        list.preferring(&kg()).preferred(),
        None,
        "never outside the list"
    );
}

#[test]
fn amount_and_unit_become_one_measure_exactly_as_entered() {
    let m = input(money()).value(&amount("12.50", eur()));
    assert_eq!(m.measure(), Ok(Some(amount("12.50", eur()))));
    assert_eq!(
        m.measure().unwrap().unwrap().to_parts(),
        ("12.50".to_owned(), "iso4217:EUR".to_owned())
    );
}

#[test]
fn the_preferred_unit_starts_a_new_value_and_never_changes_a_given_one() {
    let fresh = input(money());
    assert_eq!(fresh.measure(), Ok(None), "no amount is no value");
    let given = input(money()).value(&amount("1", eur()));
    assert_eq!(
        given.measure().unwrap().unwrap().unit,
        eur(),
        "USD is preferred, EUR was given"
    );
}

#[test]
fn problems_name_the_part_that_is_wrong() {
    let units = money();
    let outside = input(Arc::clone(&units)).value(&amount("3", kg()));
    assert_eq!(outside.problem(), Some(Problem::NotInList));
    assert_eq!(input(units).value(&amount("3", eur())).problem(), None);
}

#[test]
fn the_unit_word_comes_from_say_and_falls_back_to_the_code() {
    let named: Arc<dyn Say> = Arc::new(|key: &str| match key {
        "unit.iso4217:EUR" => "euro".to_owned(),
        other => other.to_owned(),
    });
    assert_eq!(unit_label(&eur(), named.as_ref()), "euro");
    assert_eq!(unit_label(&usd(), named.as_ref()), "USD");
    assert_eq!(unit_label(&kg(), &KeysAsText), "KGM");
    assert_eq!(
        measure_text(&amount("0.30", eur()), named.as_ref()),
        "0.30 euro"
    );
    assert_eq!(measure_text(&amount("500", kg()), &KeysAsText), "500 KGM");
}

#[test]
fn the_input_draws_and_tells_the_owner_nothing_before_a_change() {
    let _g = serial();
    let told = Arc::new(Mutex::new(Vec::<Option<Measure>>::new()));
    let sink = Arc::clone(&told);
    let m = input(money()).on_change(move |m| sink.lock().unwrap().push(m.cloned()));
    let tree = layout(m.build(), 600.0, 200.0);
    assert!(
        tree.query_by_id("measure-value-number").is_some(),
        "the amount field is drawn"
    );
    assert!(told.lock().unwrap().is_empty());
}
