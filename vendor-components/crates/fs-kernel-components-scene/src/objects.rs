//! Pattern: Identity Map – what the host remembers of the tree it sent: kind, parent and label of every object.

use std::collections::HashMap;

use fs_interfaces::object::Node;
use fs_kernel_scene_stage::vocabulary::field;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    pub(crate) of: String,
    pub(crate) parent: String,
    pub(crate) label: Option<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Objects(HashMap<String, Seen>);

impl Objects {
    /// Remember `node` (a node of the scene tree) and everything below it, hanging on `parent`.
    pub(crate) fn learn(&mut self, node: &Node, parent: &str) {
        let value = |path: &str| {
            node.values
                .iter()
                .find(|v| v.path == path)
                .map(|v| v.text.clone())
        };
        if !node.id.is_empty() {
            let seen = Seen {
                of: value(field::OF).unwrap_or_default(),
                parent: parent.to_owned(),
                label: value(field::LABEL),
            };
            self.0.insert(node.id.clone(), seen);
        }
        for child in &node.children {
            self.learn(child, &node.id);
        }
    }

    pub(crate) fn get(&self, id: &str) -> Option<&Seen> {
        self.0.get(id)
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}
