//! The items of a tree as elements.
//!
//! Pattern: Adapter — the visible rows of the pure `State` become `treeitem` elements that report back to the handle `Tree`.

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_core::actor_mark::element;

use super::model::State;
use super::view::Tree;

/// How far a level is indented, in pixels.
const INDENT: f32 = 16.0;

impl Tree {
    pub(super) fn items(&self) -> Div {
        let state = self.slot();
        self.branch(&state, state.roots(), 1)
    }

    fn branch(&self, state: &State, siblings: &[usize], level: usize) -> Div {
        let mut column = div().flex_col();
        for (p, &node) in siblings.iter().enumerate() {
            let row = state.row(node, level, siblings.len(), p + 1);
            let mut item = self.item(state, &row);
            if row.expanded == Some(true) {
                item = item.child(
                    div()
                        .id(format!("{}-group-{}", self.id, row.key))
                        .class("fs-treeitem-group")
                        .attr("role", "group")
                        .child(self.branch(state, state.children_of(node), level + 1)),
                );
            }
            column = column.child(item);
        }
        column
    }

    /// The item: the `treeitem` carries the roles and numbers; the row inside it is what is drawn, clicked and marked.
    fn item(&self, state: &State, row: &super::model::Row) -> Div {
        let picked = match &self.records {
            Some(events) => events.is_chosen(&row.key),
            None => state.picked() == Some(row.node),
        };
        let mut item = div()
            .id(format!("{}-item-{}", self.id, row.key))
            .class("fs-treeitem")
            .attr("role", "treeitem")
            .attr("aria-level", row.level.to_string())
            .attr("aria-setsize", row.set_size.to_string())
            .attr("aria-posinset", row.pos.to_string())
            .attr("aria-selected", if picked { "true" } else { "false" });
        if let Some(open) = row.expanded {
            item = item.attr("aria-expanded", if open { "true" } else { "false" });
        }
        let mut line = div()
            .id(format!("{}-row-{}", self.id, row.key))
            .class("fs-treeitem-row");
        if picked {
            line = line.class("fs-treeitem-picked");
        }
        if state.cursor() == Some(row.node) {
            line = line.class("fs-treeitem-current");
        }
        let mark = match row.expanded {
            Some(true) => "\u{25BE}",
            Some(false) => "\u{25B8}",
            None => " ",
        };
        let (this, node) = (self.clone(), row.node);
        let (menu, menu_key) = (self.clone(), row.key.clone());
        #[allow(clippy::cast_precision_loss)]
        let indent = INDENT * (row.level - 1) as f32;
        let line = line
            .on_click(move |ctx| {
                if ctx.mouse_button != 2 {
                    this.click(node);
                }
            })
            .on_right_click(move |ctx| menu.menu_on(&menu_key, (ctx.mouse_x, ctx.mouse_y)))
            .child(div().w(indent).h(1.0).attr("aria-hidden", "true"))
            .child(
                div()
                    .class("fs-treeitem-mark")
                    .attr("aria-hidden", "true")
                    .child(text(mark)),
            )
            .child(text(row.label.clone()).class("fs-treeitem-label"));
        item.child(match self.marks.get(&row.key) {
            Some(mark) => line.child(element(mark)),
            None => line,
        })
    }
}
