//! Showing many items and choosing among them.
//!
//! Pattern: Mixin over a State object – the items in order, the current one and the selection live in [`Selection`].

use std::sync::{Arc, Mutex};

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::{Listing, Told, done, lock};
use crate::component::{ItemKey, Mounted, ViewState, word_name};
use crate::form_write::{FormWrite, Gesture, trigger};
use crate::key::{Key, KeyEvent};
use crate::page_scope::{NoScope, PageScope};
use crate::place_info::PlaceInfo;
use crate::roving;
use crate::state::Reason;

word_name!(
    /// The scope a selection is reported into (the switch `scope` of the place, read once at the edge).
    ScopeName
);

/// Pattern: Value Object with Null Object – where a selection is reported: the port and the scope name.
#[derive(Clone, Debug)]
pub struct Report {
    scope: Arc<dyn PageScope>,
    name: Option<ScopeName>,
}

impl Report {
    /// Report into `scope` under the scope name of `place` (`PlaceInfo::scope_name`, read once here).
    pub fn new(scope: Arc<dyn PageScope>, place: &PlaceInfo) -> Self {
        // a switch that is no word reports to nobody
        let name = ScopeName::parse(place.scope_name()).ok();
        Self { scope, name }
    }

    /// Report to nobody (Null Object: `NoScope`).
    #[must_use]
    pub fn nobody() -> Self {
        Self {
            scope: Arc::new(NoScope),
            name: None,
        }
    }

    /// The first selected record, or nothing, into the scope.
    fn tell(&self, selected: &Picked) {
        let Some(name) = &self.name else {
            return;
        };
        let record = selected.0.iter().find_map(|item| match item {
            ItemKey::Record(_) => Some(item.as_text()),
            ItemKey::Choice(_) => None,
        });
        self.scope.choose(name.as_str(), record.as_deref());
    }
}

/// Pattern: Value Object – the items chosen, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picked(pub Vec<ItemKey>);

/// What [`Selection`] keeps.
struct Marked {
    items: Vec<ItemKey>,
    current: Option<ItemKey>,
    selected: Picked,
}

/// Pattern: State – the items in order and what is selected, written once for every component. `activate` and `menu` go out
/// as the triggers of [`crate::form_write::trigger`]; the selection is reported to the [`PageScope`].
pub struct Selection {
    sink: Arc<dyn FormWrite>,
    report: Report,
    marked: Mutex<Marked>,
}

impl Selection {
    /// An empty selection; the items come only through [`Selection::renew`] (mount = construct empty + first tell).
    pub fn new(sink: Arc<dyn FormWrite>, report: Report) -> Self {
        Self {
            sink,
            report,
            marked: Mutex::new(Marked {
                items: Vec::new(),
                current: None,
                selected: Picked::default(),
            }),
        }
    }

    /// Send the gesture `word` for `item` out through the write port.
    fn fire(&self, word: &str, item: &ItemKey) -> Told {
        {
            let mut marked = lock(&self.marked);
            if !marked.items.contains(item) {
                return not_here();
            }
            marked.current = Some(item.clone());
        }
        match self
            .sink
            .fire(Gesture::new(word), Some(&item.as_text()), &[])
        {
            Ok(_) => done(true),
            Err(refused) => Told::No(Reason::of_write(&refused)),
        }
    }

    /// Take the items of `listing`: the selection keeps only keys still present; `current` stays if present, else the next
    /// item after its old position, else the one before, else none; a changed selection is reported ONCE.
    pub fn renew(&self, listing: &Listing) -> Told {
        let (changed, selection) = {
            let mut marked = lock(&self.marked);
            let items = listing.items();
            let there = |item: &ItemKey| items.contains(item);
            let mut selected = marked.selected.clone();
            selected.0.retain(there);
            let current = marked.current.as_ref().and_then(|current| {
                let old = &marked.items;
                match old.iter().position(|item| item == current) {
                    _ if there(current) => Some(current.clone()),
                    Some(at) => old[at + 1..]
                        .iter()
                        .find(|item| there(item))
                        .or_else(|| old[..at].iter().rev().find(|item| there(item)))
                        .cloned(),
                    None => None,
                }
            });
            let selection = (selected != marked.selected).then(|| selected.clone());
            let changed = selection.is_some()
                || current != marked.current
                || items != marked.items.as_slice();
            marked.items = items.to_vec();
            marked.current = current;
            marked.selected = selected;
            (changed, selection)
        };
        if let Some(selection) = selection {
            self.report.tell(&selection);
        }
        done(changed)
    }

    /// The items in order.
    pub fn items(&self) -> Vec<ItemKey> {
        lock(&self.marked).items.clone()
    }

    /// The item the keyboard is on.
    pub fn current(&self) -> Option<ItemKey> {
        lock(&self.marked).current.clone()
    }

    /// The selected items.
    pub fn selected(&self) -> Picked {
        lock(&self.marked).selected.clone()
    }

    /// Select `item`.
    pub fn select(&self, item: &ItemKey) -> Told {
        let selection = Picked(vec![item.clone()]);
        let (moved, reselected) = {
            let mut marked = lock(&self.marked);
            if !marked.items.contains(item) {
                return not_here();
            }
            let moved = marked.current.as_ref() != Some(item);
            let reselected = marked.selected != selection;
            marked.current = Some(item.clone());
            marked.selected = selection.clone();
            (moved, reselected)
        };
        if reselected {
            self.report.tell(&selection);
        }
        done(moved || reselected)
    }

    /// Open or run `item` (click, Enter; in 3D: `picked`).
    pub fn activate(&self, item: &ItemKey) -> Told {
        self.fire(trigger::ACTIVATE, item)
    }

    /// Ask for the context menu of `item`.
    pub fn menu(&self, item: &ItemKey) -> Told {
        self.fire(trigger::MENU, item)
    }

    /// A key of the roving rule.
    pub fn key(&self, key: KeyEvent) -> Told {
        let (items, current) = {
            let marked = lock(&self.marked);
            (marked.items.clone(), marked.current.clone())
        };
        let at = current
            .as_ref()
            .and_then(|current| items.iter().position(|item| item == current));
        let to = match key.key {
            Key::Up | Key::Down | Key::Left | Key::Right | Key::Home | Key::End => {
                roving::along(items.len(), at, key.key)
            }
            Key::Enter | Key::Activate => {
                return current.map_or(Told::Nothing, |item| self.activate(&item));
            }
            Key::Space => return current.map_or(Told::Nothing, |item| self.select(&item)),
            _ => return Told::Nothing,
        };
        // at an end the keyboard stays where it is
        let Some(next) = to.and_then(|to| items.get(to)) else {
            return done(false);
        };
        let moved = current.as_ref() != Some(next);
        lock(&self.marked).current = Some(next.clone());
        done(moved)
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        let marked = lock(&self.marked);
        let mut view = ViewState::EMPTY;
        for item in &marked.selected.0 {
            view.push_item("selected", item);
        }
        if let Some(current) = &marked.current {
            view.push_item("current", current);
        }
        view
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let selected = Picked(view.items("selected"));
        let current = view.items("current").into_iter().next();
        let (moved, reselected) = {
            let mut marked = lock(&self.marked);
            let moved = marked.current != current;
            let reselected = marked.selected != selected;
            marked.current = current;
            marked.selected = selected.clone();
            (moved, reselected)
        };
        if reselected {
            self.report.tell(&selected);
        }
        done(moved || reselected)
    }
}

/// The item is not in the set.
fn not_here() -> Told {
    Told::No(Reason::refused(404, "item-not-here"))
}

/// Pattern: Mixin over a State object – many items.
pub trait ShowsMany: Mounted {
    /// The ONE accessor a component writes.
    fn many(&self) -> &Selection;

    /// Select `item`.
    fn select(&self, item: &ItemKey) -> Told {
        self.many().select(item)
    }

    /// Activate `item`.
    fn activate(&self, item: &ItemKey) -> Told {
        self.many().activate(item)
    }

    /// The menu of `item`.
    fn menu(&self, item: &ItemKey) -> Told {
        self.many().menu(item)
    }
}
