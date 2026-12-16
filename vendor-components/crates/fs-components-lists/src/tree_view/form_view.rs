//! The tree as a [`FormView`] of the form `tree`: the channels `parent` (the key of the node above, none for a root) and `label`.
//! A node is a record: it reports the choice to the page scope and sends `activate` and `menu` ([`ChoosingRows`]). It draws the
//! tree with roles and keys (`crate::tree`), the one that knows the menu key.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, [`TreeNode`]s out, a [`Tree`] drawn).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::actor_mark::Marks;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::keys::{Key, KeyEvent};
use fs_components_core::row_commands::ChoosingRows;

use super::TreeNode;
use crate::list::ListBinding;
use crate::tree::Tree;

/// The widget this view is (`widget` of the block `tree`).
pub const WIDGET: &str = "TreeView";

unit_view! {
    /// The view of the block `tree`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let tree = make(&input, &ctx, &HashSet::new());
        Box::new(MountedTree(Mutex::new((ctx, tree, input.rows))))
    }
}

/// The tree over `input`; every parent is open but the ones in `closed`.
fn make(input: &FormInput, ctx: &DrawCtx, closed: &HashSet<String>) -> Tree {
    // the labels come through the list binding (the one that checks the text); the shape (parent) stays the tree's
    let labels: HashMap<String, String> = ListBinding::legacy_rows(input, ctx)
        .rows
        .into_iter()
        .map(|(key, mut cells)| (key, cells.swap_remove(0)))
        .collect();
    let mut top = roots_labelled(&input.rows, &|r| {
        labels
            .get(&r.key)
            .cloned()
            .unwrap_or_else(|| r.label_in("label", &*ctx.say))
    });
    close(&mut top, closed);
    Tree::new(&top)
        .id("rows")
        .marked(Marks::of(&input.rows, ctx))
        .rows_of(Arc::new(ChoosingRows::in_window(ctx)))
}

fn close(nodes: &mut [TreeNode], closed: &HashSet<String>) {
    for node in nodes {
        node.open &= !closed.contains(&node.key);
        close(&mut node.children, closed);
    }
}

/// The context, the tree and the records it shows.
struct MountedTree(Mutex<(DrawCtx, Tree, Vec<FormRow>)>);

impl MountedTree {
    fn tree(&self) -> Tree {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone()
    }
}

impl BlincMounted for MountedTree {
    fn build(&self, width: f32, _height: f32) -> Div {
        div().w(width).flex_col().child(self.tree().build())
    }
}

impl Mounted for MountedTree {
    /// New rows: what the reader closed stays closed and the cursor stays on its item.
    fn refresh(&self, input: FormInput) {
        let (choosing, before) = {
            let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let closed = held
                .2
                .iter()
                .filter(|r| held.2.iter().any(|c| c.get("parent") == Some(&r.key)))
                .filter(|r| !held.1.is_open(&r.key))
                .map(|r| r.key.clone())
                .collect();
            let fresh = make(&input, &held.0, &closed);
            if let Some(key) = held.1.cursor_key() {
                fresh.go_to(&key);
            }
            held.1 = fresh;
            let before = std::mem::replace(&mut held.2, input.rows.clone());
            (ChoosingRows::in_window(&held.0), before)
        };
        // told outside the lock: whoever hears the choice may draw this tree at once
        choosing.drop_removed(&before, &input);
    }

    fn key(&self, key: Key) -> bool {
        self.tree().press(KeyEvent::new(key))
    }
}

/// The nodes under `parent` with the label of a row from the form (the legacy reading; the view itself uses the binding's).
#[cfg(test)]
fn nodes(
    rows: &[FormRow],
    parent: Option<&str>,
    seen: &mut Vec<String>,
    say: &dyn Fn(&str) -> String,
) -> Vec<TreeNode> {
    nodes_labelled(rows, parent, seen, &|r| r.label_in("label", say))
}

/// The nodes under `parent` with the label of a row given by `label`: a row seen twice on the way (a loop in the data) is cut,
/// never followed forever.
fn nodes_labelled(
    rows: &[FormRow],
    parent: Option<&str>,
    seen: &mut Vec<String>,
    label: &dyn Fn(&FormRow) -> String,
) -> Vec<TreeNode> {
    let mut out = Vec::new();
    for row in rows.iter().filter(|r| r.get("parent") == parent) {
        if seen.contains(&row.key) {
            continue;
        }
        seen.push(row.key.clone());
        let mut node = TreeNode::new(&row.key, label(row));
        node.children = nodes_labelled(rows, Some(&row.key), seen, label);
        node.open = true;
        out.push(node);
    }
    out
}

/// The roots: rows without a parent, rows whose parent is not in the data (shown at the top), and then every row still unseen,
/// which can only be a pure loop (a -> b -> a): the first of it becomes a root, the loop is cut there. Never dropped.
#[cfg(test)]
fn roots(rows: &[FormRow], say: &dyn Fn(&str) -> String) -> Vec<TreeNode> {
    roots_labelled(rows, &|r| r.label_in("label", say))
}

/// [`roots`] with the label of a row given by `label`.
fn roots_labelled(rows: &[FormRow], label: &dyn Fn(&FormRow) -> String) -> Vec<TreeNode> {
    let mut seen = Vec::new();
    let mut out = nodes_labelled(rows, None, &mut seen, label);
    let mut root = |row: &FormRow, seen: &mut Vec<String>| {
        seen.push(row.key.clone());
        let mut node = TreeNode::new(&row.key, label(row));
        node.children = nodes_labelled(rows, Some(&row.key), seen, label);
        node.open = true;
        out.push(node);
    };
    for row in rows {
        let orphan = row
            .get("parent")
            .is_some_and(|p| !rows.iter().any(|r| r.key == p));
        if orphan && !seen.contains(&row.key) {
            root(row, &mut seen);
        }
    }
    for row in rows {
        if !seen.contains(&row.key) {
            root(row, &mut seen);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{FormRow, TreeNode, nodes, roots};

    fn row(key: &str, parent: &str) -> FormRow {
        FormRow::of(key, &[("parent", parent), ("label", key)])
    }

    #[test]
    fn the_tree_is_built_from_the_channels_parent_and_label_and_an_orphan_is_a_root() {
        let rows = [row("a", ""), row("b", "a"), row("c", "b"), row("x", "gone")];
        let r = roots(&rows, &str::to_owned);
        assert_eq!(
            r.iter().map(|n| n.key.as_str()).collect::<Vec<_>>(),
            ["a", "x"]
        );
        assert_eq!(r[0].count(), 3);
    }

    #[test]
    fn a_loop_in_the_data_ends() {
        let rows = [row("a", "b"), row("b", "a")];
        assert!(nodes(&rows, Some("b"), &mut Vec::new(), &str::to_owned).len() <= 1);
        // a pure loop is not lost: both records are shown, once each
        let total: usize = roots(&rows, &str::to_owned)
            .iter()
            .map(TreeNode::count)
            .sum();
        assert_eq!(total, 2);
    }

    #[test]
    fn a_loop_beside_a_normal_tree_loses_nothing() {
        let rows = [row("a", ""), row("b", "a"), row("x", "y"), row("y", "x")];
        let total: usize = roots(&rows, &str::to_owned)
            .iter()
            .map(TreeNode::count)
            .sum();
        assert_eq!(total, 4);
    }
}
