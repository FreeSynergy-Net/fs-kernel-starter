//! The line under the board and the frame at the side.
//!
//! Pattern: Adapter (split from `view.rs`); the move buttons of the frame are `view_move.rs`.

use crate::bench::BoardBench;
use crate::requests::ColumnAction;
use crate::state::BoardState;
use crate::view::DETAIL_W;
use blinc_cn::cn;
use blinc_cn::components::button::ButtonVariant;
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_widgets::disabled::{Disabled, Why};
use std::sync::Arc;
impl BoardBench {
    pub(crate) fn line(&self, state: &BoardState) -> Option<Div> {
        let id = &self.id;
        let button =
            |tag: &str, word: &str, variant: ButtonVariant, f: Box<dyn Fn() + Send + Sync>| {
                div().id(format!("{id}-{tag}")).w_fit().child(
                    cn::button(word.to_string())
                        .variant(variant)
                        .on_click(move |_| f()),
                )
            };
        if let Some((_, question)) = state.question() {
            let (yes, no) = (self.clone(), self.clone());
            return Some(
                div()
                    .id(format!("{id}-question"))
                    .class("fs-board-line")
                    .flex_row()
                    .items_center()
                    .child(text(question.text.clone()).class("fs-board-line-text"))
                    .child(button(
                        "yes",
                        &self.labels.yes,
                        ButtonVariant::Primary,
                        Box::new(move || yes.answer_question(true)),
                    ))
                    .child(button(
                        "no",
                        &self.labels.no,
                        ButtonVariant::Ghost,
                        Box::new(move || no.answer_question(false)),
                    )),
            );
        }
        if let Some(cards) = self.pending_many() {
            let (yes, no) = (self.clone(), self.clone());
            return Some(
                div()
                    .id(format!("{id}-many"))
                    .class("fs-board-line")
                    .flex_row()
                    .items_center()
                    .child(text(self.labels.create_many(cards.len())).class("fs-board-line-text"))
                    .child(button(
                        "many-yes",
                        &self.labels.create,
                        ButtonVariant::Primary,
                        Box::new(move || yes.answer_many(true)),
                    ))
                    .child(button(
                        "many-no",
                        &self.labels.no,
                        ButtonVariant::Ghost,
                        Box::new(move || no.answer_many(false)),
                    )),
            );
        }
        let notice = state.notice()?;
        let mut line = div()
            .id(format!("{id}-notice"))
            .class("fs-board-line")
            .flex_row()
            .items_center()
            .child(text(notice.text.clone()).class("fs-board-line-text"));
        if notice.refused {
            line = line.class("fs-board-line-refused");
        }
        if notice.undo.is_some() {
            let undo = self.clone();
            line = line.child(button(
                "undo",
                &self.labels.undo,
                ButtonVariant::Ghost,
                Box::new(move || undo.undo()),
            ));
        }
        Some(line)
    }

    pub(crate) fn detail_frame(
        &self,
        card: &str,
        frame: &crate::detail::DetailFrame,
        height: f32,
    ) -> Div {
        let id = &self.id;
        let close = self.clone();
        let mut d = div()
            .id(format!("{id}-detail"))
            .class("fs-board-detail")
            .flex_col()
            .w(DETAIL_W)
            .h(height)
            .flex_shrink_0()
            .child(
                div()
                    .class("fs-board-detail-top")
                    .flex_row()
                    .items_center()
                    .child(text(frame.path.clone()).class("fs-board-detail-path"))
                    .child(div().flex_1())
                    .child(
                        div()
                            .id(format!("{id}-detail-close"))
                            .class("fs-board-detail-close")
                            .attr("role", "button")
                            .attr("aria-label", self.labels.close.as_str())
                            .cursor_pointer()
                            .child(text("\u{2715}"))
                            .on_click(move |_| close.close_detail()),
                    ),
            )
            .child(text(frame.title.clone()).class("fs-board-detail-title"));
        for (i, (name, value)) in frame.properties.iter().enumerate() {
            let value_text = if value.is_empty() {
                self.unset(card, name, &format!("{id}-detail-set-{i}"))
            } else {
                div().child(text(value.clone()).class("fs-board-detail-value"))
            };
            d = d.child(
                div()
                    .class("fs-board-detail-prop")
                    .flex_row()
                    .child(text(name.clone()).class("fs-board-detail-name"))
                    .child(value_text),
            );
        }
        for (i, (name, slot)) in frame.elements().iter().enumerate() {
            let line = slot.line();
            let value_text = if slot.reason().is_some() {
                // the plan said why there is no value: the reason is drawn as it came, never the grey "set" invitation
                div().child(
                    text(line)
                        .id(format!("{id}-detail-element-{i}-reason"))
                        .class("fs-board-detail-reason"),
                )
            } else if line.is_empty() {
                self.unset(card, name, &format!("{id}-detail-element-{i}-set"))
            } else {
                div().child(text(line).class("fs-board-detail-value"))
            };
            d = d.child(
                div()
                    .id(format!("{id}-detail-element-{i}"))
                    .class("fs-board-detail-prop")
                    .class("fs-board-detail-element")
                    .flex_row()
                    .child(text(name.clone()).class("fs-board-detail-name"))
                    .child(value_text),
            );
        }
        if frame.more_elements() > 0 {
            d = d.child(
                text(self.labels.more(frame.more_elements()))
                    .id(format!("{id}-detail-more"))
                    .class("fs-board-detail-unset"),
            );
        }
        d = d.child(self.move_buttons(card));
        if let (Some((pid, word)), Some(content)) = (&frame.primary, &self.detail) {
            let (content, card, pid) = (Arc::clone(content), card.to_owned(), pid.clone());
            d = d.child(
                div()
                    .class("fs-board-detail-actions")
                    .id(format!("{id}-detail-primary"))
                    .w_fit()
                    .child(
                        cn::button(word.clone())
                            .variant(ButtonVariant::Primary)
                            .on_click(move |_| content.primary(&card, &pid)),
                    ),
            );
        }
        d
    }

    /// The button "set" of an empty line `name`: runs what the content says fills it; nothing does: the same button disabled
    /// ("not finished yet" in its tooltip), the press runs nothing.
    fn unset(&self, card: &str, name: &str, id: &str) -> Div {
        let fill = self.detail.as_ref().and_then(|c| c.fill(card, name));
        let mut inner = cn::button(self.labels.detail_set.clone()).variant(ButtonVariant::Ghost);
        let live = fill.is_some();
        if let Some(fill) = fill {
            let origin = id.to_owned();
            inner = inner.on_click(move |_| fill(&origin));
        }
        let button = div().id(id).w_fit().child(inner);
        if live {
            return button;
        }
        Disabled::new(id, Why::Unsupported, &self.labels.why).wrap(button)
    }

    /// What a column's short menu offers, as actions the program can do: rename, set the limit, fold, edit the columns.
    pub fn column_menu_actions() -> [ColumnAction; 4] {
        [
            ColumnAction::Rename,
            ColumnAction::SetLimit,
            ColumnAction::Collapse,
            ColumnAction::EditColumns,
        ]
    }
}
