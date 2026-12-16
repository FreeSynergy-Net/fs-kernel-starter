//! `detail-page`: the page of one record read from `single-record` (values by path, several = several cards under ONE label).
//!
//! Tests: pure reading tests over `FormInput` and the sheet; the element is looked at by its ids (`<name>-field-<section>-<field>[-<n>]`).
//!
//! Mutants (each must turn a test red):
//! - the last value of a repeated field wins ("never keep only one") -> `two_emails_are_two_values_of_one_field`
//! - a value is taken by position, a missing field shifts the rest   -> `a_field_without_a_value_shifts_nothing`
//! - an empty value is drawn as a card, or a further value adds none -> `empty_values_are_not_drawn_and_a_further_value_is_a_card`
//! - an older Minor (1.0.0) is refused                               -> `a_record_of_the_old_minor_is_read_the_same_way`
//! - `sheet` leaves `marks` empty                              -> `a_kind_key_in_the_channel_mark_marks_the_page`
//! - a value that is no key gives no mark, or its text is shown -> `a_value_that_is_no_kind_key_is_still_marked_and_never_shown_as_it_is`
//! - the word does not follow the reader's language           -> `a_kind_key_in_the_channel_mark_marks_the_page`
//! - a kind without an object is silently not marked          -> `a_kind_without_an_object_is_still_marked`
//! - a phone field is drawn as plain text                     -> `a_phone_field_has_the_freedesktop_phone_icon`

mod common;

use std::sync::Arc;

use blinc_layout::prelude::RenderTree;
use fs_components_core::actor_mark::Mark;
use fs_components_core::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::detail_page::form_view::{FIELDS, sheet};
use fs_components_widgets::detail_page::{Field, FieldKind, Section, Sheet, page};
use fs_components_words::Locale;

fn field(name: &str, block: &str) -> FieldInfo {
    FieldInfo::new(name, block)
}

fn input(form: &str, values: &[(&str, &str)]) -> FormInput {
    let map = vec![(
        FIELDS.to_owned(),
        ["organizations", "emails", "phones"]
            .map(str::to_owned)
            .to_vec(),
    )];
    let row = FormRow::from_values(
        "amara",
        Vec::new(),
        &map,
        values
            .iter()
            .map(|(p, t)| (*p, *t))
            .chain([("label", "Amara Okafor")].map(|(p, t)| (p, t))),
    )
    .with_values("label", &[("name", "Amara Okafor")]);
    FormInput {
        form: form.to_owned(),
        rows: vec![row],
        channels: vec![ChannelInfo {
            name: FIELDS.to_owned(),
            fields: vec![
                field("organizations", "field-text"),
                field("emails", "field-email"),
                field("phones", "field-phone"),
            ],
            choices: Vec::new(),
        }],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx(locale: Locale) -> DrawCtx {
    DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(|k: &str| k.to_owned()),
        locale,
        Arc::new(NoWrite),
        Arc::new(|| input("single-record@1.2.0", &[])),
    )
}

fn read(input: &FormInput) -> Sheet {
    sheet(input, &input.rows[0], &ctx(Locale::english()))
}

fn fields(s: &Sheet) -> &[Field] {
    &s.sections[0].fields
}

#[test]
fn two_emails_are_two_values_of_one_field() {
    let i = input(
        "single-record@1.2.0",
        &[
            ("emails", "amara@example.org"),
            ("emails", "a.okafor@work.example"),
        ],
    );
    let s = read(&i);
    assert_eq!(s.title, "Amara Okafor");
    let emails = fields(&s).iter().find(|f| f.label == "emails").unwrap();
    assert_eq!(
        emails.values,
        ["amara@example.org", "a.okafor@work.example"]
    );
    assert_eq!(
        emails.kind,
        FieldKind::Mail,
        "the kind comes from the block of the field"
    );
}

#[test]
fn a_field_without_a_value_shifts_nothing() {
    // `organizations` has no value: the e-mail must not slide into its place, the phone stays a phone
    let i = input(
        "single-record@1.2.0",
        &[
            ("emails", "amara@example.org"),
            ("phones", "+49 30 1234567"),
        ],
    );
    let s = read(&i);
    let labels: Vec<&str> = fields(&s).iter().map(|f| f.label.as_str()).collect();
    assert_eq!(labels, ["emails", "phones"], "no field `organizations`");
    assert_eq!(fields(&s)[1].values, ["+49 30 1234567"]);
    assert_eq!(fields(&s)[1].kind, FieldKind::Phone);
}

#[test]
fn a_record_of_the_old_minor_is_read_the_same_way() {
    // 1.0.0 has one value per field; a tolerant reader takes what comes, also if it were repeated
    let one = read(&input(
        "single-record@1.0.0",
        &[("emails", "amara@example.org")],
    ));
    assert_eq!(fields(&one)[0].values, ["amara@example.org"]);
    let many = read(&input(
        "single-record@1.0.0",
        &[("emails", "a@x.org"), ("emails", "b@x.org")],
    ));
    assert_eq!(fields(&many)[0].values.len(), 2, "never keep only one");
}

#[test]
fn a_record_without_fields_is_a_page_with_a_name() {
    let s = read(&input("single-record@1.2.0", &[]));
    assert_eq!(s.title, "Amara Okafor");
    assert_eq!(fields(&s), []);
}

#[test]
fn empty_values_are_not_drawn_and_a_further_value_is_a_card() {
    let _g = common::serial();
    let s = Sheet::new(
        "Amara Okafor",
        vec![Section::new(
            "",
            vec![
                Field::many(
                    "E-mail",
                    vec!["a@x.org".into(), "b@x.org".into(), String::new()],
                )
                .kind(FieldKind::Mail),
                Field::new("Phone", "  "),
            ],
        )],
    );
    // an empty value and a field of only empty values are not drawn: ids -0-0 and -0-0-1 exist, -0-0-2 and the phone do not
    let mut tree = RenderTree::from_element(&page(&s, "p", "", &|_, _| Vec::new()));
    tree.compute_layout(400.0, 600.0);
    let has = |id: &str| tree.element_registry().get(id).is_some();
    assert!(has("p-field-0-0") && has("p-field-0-0-1"));
    assert!(!has("p-field-0-0-2") && !has("p-field-0-1"));
}

fn marked(value: &str, locale: Locale) -> Vec<(String, &'static str)> {
    let mut i = input("single-record@1.2.0", &[]);
    i.rows[0] = i.rows[0].clone().with_values("mark", &[("kind", value)]);
    sheet(&i, &i.rows[0], &ctx(locale))
        .marks
        .iter()
        .map(|m: &Mark| (m.word().to_owned(), m.icon().as_str()))
        .collect()
}

#[test]
fn a_kind_key_in_the_channel_mark_marks_the_page() {
    assert_eq!(
        marked("core.ai", Locale::english()),
        [("AI".to_owned(), "computer")]
    );
    assert_eq!(
        marked("core.ai", Locale::parse("de").unwrap()),
        [("KI".to_owned(), "computer")]
    );
    assert_eq!(marked("", Locale::english()), []);
    assert_eq!(read(&input("single-record@1.2.0", &[])).marks, []);
}

#[test]
fn a_value_that_is_no_kind_key_is_still_marked_and_never_shown_as_it_is() {
    for value in ["AI", "ai", "core.AI", "core.ai ", "application"] {
        assert_eq!(
            marked(value, Locale::english()),
            [("unknown kind".to_owned(), "dialog-information")],
            "{value}"
        );
    }
    assert_eq!(
        marked("AI", Locale::parse("de").unwrap()),
        [("unbekannte Art".to_owned(), "dialog-information")]
    );
}

#[test]
fn a_kind_without_an_object_is_still_marked() {
    assert_eq!(
        marked("de.verein", Locale::english()),
        [("de.verein".to_owned(), "dialog-information")]
    );
}

#[test]
fn a_phone_field_has_the_freedesktop_phone_icon() {
    assert_eq!(
        FieldKind::of_block("field-phone").glyph().icon_name(),
        "call-start"
    );
}

#[test]
fn only_a_record_with_a_picture_channel_has_a_face() {
    let faceless = |preview: bool| {
        let mut i = input("single-record@1.2.0", &[]);
        if preview {
            i.channels.push(ChannelInfo {
                name: "preview".to_owned(),
                fields: vec![field("media", "")],
                choices: Vec::new(),
            });
        }
        sheet(&i, &i.rows[0], &ctx(Locale::english())).faceless
    };
    assert!(faceless(false), "a program or a source is no person");
    assert!(!faceless(true));
}
