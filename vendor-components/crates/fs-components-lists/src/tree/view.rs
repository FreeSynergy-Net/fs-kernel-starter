//! The tree as an element and its handle.
//!
//! Pattern: Observer + Facade — a clonable handle over the pure `State`; a change draws the items again through `Live` (the tree's
//! own element stays, so the keyboard stays on it).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blinc_layout::div::div;
use fs_components_core::actor_mark::Marks;
use fs_components_core::row_commands::{RowCommands, RowEvents};

use super::intent::{TreeEvents, TreeIntent, from_outcome};
use super::model::{Outcome, State};
use crate::Element;
use crate::keys::{Handled, Key, KeyEvent, bind_keys, is_menu};
use crate::live::Live;
use crate::tree_view::TreeNode;

type OnPick = Arc<dyn Fn(&str) + Send + Sync>;

/// A tree. Clones share the state and the callback.
#[derive(Clone)]
pub struct Tree {
    pub(super) id: String,
    name: Option<String>,
    state: Arc<Mutex<State>>,
    live: Live,
    on_pick: Option<OnPick>,
    events: Option<Arc<dyn TreeEvents>>,
    pub(super) records: Option<Arc<dyn RowEvents>>,
    pub(super) marks: Arc<Marks>,
}

impl Tree {
    /// A tree of these top items. Ids: `<id>`, `<id>-item-<key>`, `<id>-group-<key>`.
    pub fn new(top: &[TreeNode]) -> Self {
        Self {
            id: "tree".to_owned(),
            name: None,
            state: Arc::new(Mutex::new(State::new(top))),
            live: Live::new(),
            on_pick: None,
            events: None,
            records: None,
            marks: Arc::default(),
        }
    }

    /// The prefix of the ids.
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.id);
        self
    }

    /// What the tree is called (`aria-label`): "Folders".
    #[must_use]
    pub fn name(mut self, name: &str) -> Self {
        self.name = Some(name.to_owned());
        self
    }

    /// Call `handler` with the key of the item the person picks (click, Enter, Space).
    #[must_use]
    pub fn on_pick(mut self, handler: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.on_pick = Some(Arc::new(handler));
        self
    }

    /// Tell the host every intent (select, toggle, activate, menu). Additive: `on_pick` keeps working beside it.
    #[must_use]
    pub fn on_intent(mut self, events: impl TreeEvents + 'static) -> Self {
        self.events = Some(Arc::new(events));
        self
    }

    /// The marks of the items that are actors, drawn behind their label.
    #[must_use]
    pub fn marked(mut self, marks: Marks) -> Self {
        self.marks = Arc::new(marks);
        self
    }

    /// The items are records: a click or Enter tells `activate` (a click also opens or closes a parent), Space only chooses, a right
    /// click, Shift+F10 and the Menu key tell `menu`, and the item the owner says is chosen is marked.
    #[must_use]
    pub fn rows_of(mut self, events: Arc<dyn RowEvents>) -> Self {
        self.records = Some(events);
        self
    }

    fn commands(&self, key: &str) -> Option<RowCommands> {
        let events = self.records.clone()?;
        Some(RowCommands::new(
            format!("{}-row-{key}", self.id),
            key,
            events,
        ))
    }

    /// What an intent means to the record behind the item.
    fn record_intent(&self, intent: &TreeIntent) {
        match intent {
            TreeIntent::Activate(key) => {
                if let Some(commands) = self.commands(key) {
                    let _ = commands.activate();
                }
            }
            TreeIntent::Menu(key) => {
                if let Some(commands) = self.commands(key) {
                    let _ = commands.menu_at(commands.anchor());
                }
            }
            TreeIntent::Select(key) => {
                if let Some(events) = &self.records {
                    events.choose(key);
                }
            }
            _ => {}
        }
    }

    /// The cursor of the item with this key, kept over new data; false when the item is not there.
    pub(crate) fn go_to(&self, key: &str) -> bool {
        let mut state = self.slot();
        let node = state.find(key);
        node.is_some_and(|n| state.go(n))
    }

    /// The key of the item the cursor is on.
    pub(crate) fn cursor_key(&self) -> Option<String> {
        let state = self.slot();
        state.cursor().map(|n| state.key_of(n).to_owned())
    }

    /// The right button on an item: the cursor goes there and its menu opens at the pointer.
    pub(super) fn menu_on(&self, key: &str, at: (f32, f32)) {
        if let Some(commands) = self.commands(key) {
            self.go_to(key);
            let _ = commands.menu_at(at);
            self.live.refresh_now();
        }
    }

    pub(super) fn slot(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The key of the picked item.
    pub fn picked(&self) -> Option<String> {
        let state = self.slot();
        state.picked().map(|n| state.key_of(n).to_owned())
    }

    /// Whether the item with this key is open.
    pub fn is_open(&self, key: &str) -> bool {
        let state = self.slot();
        state.find(key).is_some_and(|n| state.is_open(n))
    }

    /// Open or close the item with this key from the program.
    pub fn set_open(&self, key: &str, open: bool) {
        let changed = {
            let mut state = self.slot();
            state.find(key).is_some_and(|n| state.set_open(n, open))
        };
        if changed {
            self.live.refresh_now();
        }
    }

    /// A press of the keyboard.
    pub fn press(&self, event: KeyEvent) -> Handled {
        // `*` arrives as code 56 with Shift (Blinc maps the logical `*` of every layout to it); the numpad `*` arrives as 56 without
        // Shift at the pin fs-blinc-3.3, like the digit 8, and is not told apart (card). Ctrl or Alt held: not a `*`.
        let key = event.key;
        let star = key == Key::Other(56) && event.shift && !event.ctrl && !event.alt;
        let (outcome, key, intents) = {
            let mut state = self.slot();
            let outcome = if is_menu(&event) {
                state.menu_at_cursor()
            } else if star {
                state.open_siblings_at_cursor()
            } else {
                state.press(key)
            };
            let (key, intents) = from_outcome(&state, outcome, key);
            (outcome, key, intents)
        };
        if outcome == Outcome::Ignored {
            return false;
        }
        self.live.refresh_now();
        self.said(key);
        for intent in &intents {
            self.record_intent(intent);
        }
        self.tell(&intents);
        true
    }

    fn tell(&self, intents: &[TreeIntent]) {
        if let Some(events) = &self.events {
            for i in intents {
                events.on_intent(i);
            }
        }
    }

    pub(super) fn click(&self, node: usize) {
        let key = {
            let mut state = self.slot();
            state.pick(node);
            if self.records.is_some() {
                let open = state.is_open(node);
                state.set_open(node, !open);
            }
            state.key_of(node).to_owned()
        };
        self.record_intent(&TreeIntent::Activate(key.clone()));
        self.live.refresh_now();
        self.tell(&[TreeIntent::Select(key.clone())]);
        self.said(Some(key));
    }

    fn said(&self, key: Option<String>) {
        if let (Some(key), Some(handler)) = (key, &self.on_pick) {
            handler(&key);
        }
    }

    /// The tree, to place in a layout.
    pub fn build(&self) -> impl Element + use<> {
        let (inner, keys) = (self.clone(), self.clone());
        let mut root = div()
            .id(&self.id)
            .class("fs-tree-root")
            .attr("role", "tree");
        if let Some(name) = &self.name {
            root = root.attr("aria-label", name);
        }
        bind_keys(
            root.child(self.live.region("items", move || inner.items())),
            Arc::new(move |event: KeyEvent| keys.press(event)),
        )
    }
}
