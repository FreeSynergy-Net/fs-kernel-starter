//! What the board draws for references where no drawn tree shows it: the tooltips and the accessible line of a card, the frame at
//! the side, the heads of the lanes with and without a head of their own. The key stays the id (lanes match it).
//!
//! Mutants (each must turn the test red): `assignee_marks` reads the keys; a lane only the cards name keeps its key as label; the
//! lane head takes `HeadRow::key`; the frame joins `FormRow::all`.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_read::{FormInput, FormRow, HeadRow, Heads};
use fs_components_core::form_write::NoWrite;
use fs_components_core::referent::{ReasonWord, Referent};
use fs_components_core::states::Load;
use fs_components_fields::Say;

use super::detail::FormDetail;
use super::source::FormSource;
use crate::bands::bands;
use crate::detail::DetailContent;
use crate::meta::{assignee_marks, card_meta};
use crate::source::BoardSource;
use crate::state::BoardState;
use crate::swimlanes::LanePlan;

const ID: &str = "id-must-not-show";
const OTHER: &str = "id-must-not-show-either";

fn input(look: &Referent) -> FormInput {
    let row = FormRow::of("a", &[("title", "T"), ("column", "x")])
        .with_values("assignee", &[("assignee", ID), ("assignee", OTHER)])
        .referring("assignee", look);
    FormInput {
        form: "cards-in-columns@1.2.0".into(),
        rows: vec![row],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        // only the first of the two assignees has a head
        heads: Some(Heads::Rows(vec![
            HeadRow::new(ID, ID).referring(look.clone()),
        ])),
    }
}

#[test]
fn no_look_of_a_reference_lets_the_id_reach_a_text() {
    let gone = ReasonWord::parse("ref-gone").expect("a word id");
    for (look, words, sign) in [
        (Referent::named("Ada Lovelace"), "Ada Lovelace", "AL"),
        (Referent::Waiting, "…", "?"),
        (Referent::Withheld(gone), "deleted", "?"),
    ] {
        let say: Arc<dyn Say> = Arc::new(|k: &str| {
            if k == "ref-gone" {
                "deleted".to_owned()
            } else {
                k.to_owned()
            }
        });
        let source = Arc::new(FormSource::new(
            input(&look),
            Arc::new(NoWrite),
            say.clone(),
        ));
        let columns = source.columns();
        let card = &columns[0].cards[0];
        assert_eq!(card.assignees, [ID, OTHER], "the keys stay for the lanes");
        assert_eq!(
            assignee_marks(card),
            vec![(sign.to_owned(), words.to_owned()); 2],
            "the sign and the tooltip"
        );
        assert!(!card_meta(card).join(" ").contains(ID), "the spoken line");

        let frame = FormDetail::new(source.clone(), say)
            .frame("a")
            .expect("the card");
        let line = format!("{words}, {words}");
        assert!(
            frame.properties.iter().any(|(_, v)| *v == line),
            "{frame:?}"
        );

        let LanePlan::On { grouping, heads } = source.lane_plan() else {
            panic!("lanes were asked for");
        };
        let state = BoardState::new(source.as_ref());
        let lanes = bands(&state, &grouping, &heads, "none");
        assert_eq!(
            [lanes[0].label.as_str(), lanes[1].label.as_str()],
            [words, words],
            "with a head and without"
        );
        assert_eq!([lanes[0].key.as_str(), lanes[1].key.as_str()], [ID, OTHER]);
    }
}
