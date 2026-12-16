//! The set as tabs, over the widget [`Tabs`].
//!
//! Pattern: Adapter — [`NamedChildren`] in, [`Tabs`] out; a choice of the person goes back to the set. The names and the choice are
//! taken from the set at every build (another list of names makes a new row), so a choice made elsewhere is shown.
//! Limits: the row of names has a fixed height (top, bottom) or width (left, right), and names that do not fit are cut off; the
//! element ids start with `frame-tabs`, also with two such frames on one page; reorder, close and move are not here.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::named_children::{Named, NamedChildren};
use fs_kernel_registry::Keyed;

use super::{DEFAULT, Edge, MountedLook, NamedChildrenLook, Panel};
use crate::keys::Key;
use crate::roving::Axis;
use crate::tabs::{Tab, Tabs};

/// The height of the row of names at the top or the bottom, in logical px.
pub const LIST_HEIGHT: f32 = 48.0;

/// The width of the column of names at the left or the right, in logical px.
pub const LIST_WIDTH: f32 = 180.0;

const ID: &str = "frame-tabs";

/// The look `tabs`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TabsLook;

impl Keyed for TabsLook {
    fn key(&self) -> &str {
        DEFAULT
    }
}

impl NamedChildrenLook for TabsLook {
    fn mount(&self, set: Arc<dyn NamedChildren>, edge: Edge) -> Box<dyn MountedLook> {
        let names = set.names();
        let row = Mutex::new((row_of(&set, &names, edge), names));
        Box::new(MountedTabsLook { set, edge, row })
    }
}

fn row_of(set: &Arc<dyn NamedChildren>, names: &[Named], edge: Edge) -> Tabs {
    let tabs = names
        .iter()
        .map(|n| {
            let tab = Tab::new(n.key.as_str(), n.label.as_str());
            if n.disabled { tab.disabled() } else { tab }
        })
        .collect();
    let set = Arc::clone(set);
    let row = Tabs::new(tabs)
        .id(ID)
        .on_select(move |key| set.choose(Some(key)));
    if edge.axis() == Axis::Vertical {
        row.vertical()
    } else {
        row
    }
}

/// The frame of an axis: the box that holds names and child, the size of the names and the size of the child.
fn arranged(axis: Axis, width: f32, height: f32) -> (Div, (f32, f32), (f32, f32)) {
    let root = div().class("fs-frame-tabs").w(width).h(height);
    match axis {
        Axis::Horizontal => (
            root.flex_col(),
            (width, LIST_HEIGHT),
            (width, (height - LIST_HEIGHT).max(0.0)),
        ),
        Axis::Vertical => (
            root.flex_row(),
            (LIST_WIDTH, height),
            ((width - LIST_WIDTH).max(0.0), height),
        ),
    }
}

struct MountedTabsLook {
    set: Arc<dyn NamedChildren>,
    edge: Edge,
    row: Mutex<(Tabs, Vec<Named>)>,
}

impl MountedTabsLook {
    /// The row as the set is now, and the chosen key. The set is asked outside the lock: its answer may call back.
    fn now(&self) -> (Tabs, Option<String>) {
        let (names, chosen) = (self.set.names(), self.set.chosen());
        let row = {
            let mut held = self.row.lock().unwrap_or_else(PoisonError::into_inner);
            if held.1 != names {
                *held = (row_of(&self.set, &names, self.edge), names);
            }
            held.0.clone()
        };
        row.follow(chosen.as_deref());
        // a key that is no name (any more) is not a choice: no child is drawn for it
        let chosen = chosen.filter(|key| row.chosen().as_deref() == Some(key));
        (row, chosen)
    }
}

impl MountedLook for MountedTabsLook {
    fn build(&self, width: f32, height: f32, panel: &Panel<'_>) -> Div {
        let (row, chosen) = self.now();
        let (root, (list_w, list_h), (child_w, child_h)) =
            arranged(self.edge.axis(), width, height);
        let list = div()
            .class("fs-frame-list")
            .w(list_w)
            .h(list_h)
            .flex_shrink_0()
            .overflow_clip()
            .flex_col()
            .child(row.build());
        let mut child = div()
            .class("fs-frame-panel")
            .w(child_w)
            .h(child_h)
            .overflow_clip()
            .flex_col();
        if let Some(key) = chosen {
            child = child
                .id(format!("{ID}-panel-{key}"))
                .attr("role", "tabpanel")
                .attr("aria-labelledby", format!("{ID}-tab-{key}"))
                .child(panel(&key, child_w, child_h));
        }
        if self.edge.names_first() {
            root.child(list).child(child)
        } else {
            root.child(child).child(list)
        }
    }

    fn key(&self, key: Key) -> bool {
        let (row, _) = self.now();
        row.press(key)
    }
}
