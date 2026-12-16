//! The name of a column that a module sends as a word id (`step.column.person`) is the sentence of the host or the module.
//!
//! Pattern: none (tests).

use fs_components_core::form_read::FormInput;
use fs_components_core::form_read::{ChannelInfo, FormRow};
use fs_components_core::states::Load;

use super::columns_said;

fn input(rows: Vec<FormRow>) -> FormInput {
    FormInput {
        form: "cards-in-columns@1.0.0".into(),
        rows,
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

#[test]
fn a_column_name_that_is_a_word_id_is_said_by_the_host_both_ways_it_arrives() {
    let say = |k: &str| match k {
        "step.column.person" => "Person".to_owned(),
        "step.column.ai" => "AI".to_owned(),
        other => other.to_owned(),
    };
    let mut named = input(vec![
        FormRow::of(
            "a",
            &[
                ("title", "A"),
                ("column", "person"),
                ("column-label", "step.column.person"),
            ],
        ),
        FormRow::of(
            "b",
            &[
                ("title", "B"),
                ("column", "machine"),
                ("column-label", "Machine"),
            ],
        ),
    ]);
    named.channels = vec![ChannelInfo {
        name: "column".into(),
        fields: Vec::new(),
        choices: vec![("ai".into(), "step.column.ai".into())],
    }];
    let titles: Vec<String> = columns_said(&named, &say)
        .into_iter()
        .map(|c| c.title)
        .collect();
    assert_eq!(titles, ["AI", "Person", "Machine"]);
}
