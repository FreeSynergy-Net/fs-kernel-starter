//! The toolbar as a [`FormView`]: one button per command line of its place (the host's lines of the slot `menu`: word, lock with
//! its reason, what it asks first). A press goes the way of a menu line (question, gesture, "Undo"), about no record of its own.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (the host's [`MenuLine`]s in, the items of a [`Toolbar`] out).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;
use fs_components_core::keys::Key;
use fs_components_core::menu::MenuLine;
use fs_components_core::page_scope::Subscription;
use fs_components_core::row_commands::FireRow;

use super::{Item, Toolbar};
use crate::live::Live;

/// The widget this view is (`widget` of the block `toolbar`).
pub const WIDGET: &str = "Toolbar";

/// The id of the bar; its buttons are `toolbar-item-<command>`.
const ID: &str = "toolbar";

unit_view! {
    /// The view of the block `toolbar`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, _input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let live = Live::new();
        // a choice on the page may lock or unlock a button: draw again
        let listening = ctx.scope.listen(Arc::new(move |_, _| live.refresh_now()));
        Box::new(MountedBar {
            bar: Arc::new(Bar {
                ctx,
                held: Mutex::new(None),
            }),
            live,
            _listening: listening,
        })
    }
}

/// The items of the lines, in the order of the host: a locked line is a disabled button that says why, never left out.
#[must_use]
pub fn items(lines: &[MenuLine], say: &dyn Fn(&str) -> String) -> Vec<Item> {
    lines.iter().map(|line| Item::of(line, say)).collect()
}

/// The context and the bar of the lines last seen (kept while the lines stay, so the keyboard keeps its place).
struct Bar {
    ctx: DrawCtx,
    held: Mutex<Option<(Vec<MenuLine>, Toolbar)>>,
}

impl Bar {
    /// The bar of what the host offers now; `None` when it offers nothing.
    fn now(&self) -> Option<Toolbar> {
        let lines = self.ctx.write.menu_lines(None);
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if held.as_ref().is_none_or(|(seen, _)| *seen != lines) {
            let bar = self.make(&lines);
            *held = Some((lines, bar));
        }
        held.as_ref()
            .filter(|(lines, _)| !lines.is_empty())
            .map(|(_, bar)| bar.clone())
    }

    fn make(&self, lines: &[MenuLine]) -> Toolbar {
        let overlays = Arc::clone(&self.ctx.overlays);
        let fire = FireRow::in_window(&self.ctx).said_to(Arc::new(move |_, reason| {
            overlays.toast(&reason.text, false);
        }));
        let offered = lines.to_vec();
        Toolbar::new(items(lines, &*self.ctx.say))
            .id(ID)
            .locale(&self.ctx.locale)
            .on_press(move |entry, _| {
                if let Some(line) = offered.iter().find(|l| l.entry == entry) {
                    fire.run_page_line(&format!("{ID}-item-{entry}"), line);
                }
            })
    }
}

struct MountedBar {
    bar: Arc<Bar>,
    live: Live,
    _listening: Subscription,
}

impl BlincMounted for MountedBar {
    fn build(&self, width: f32, _height: f32) -> Div {
        let bar = Arc::clone(&self.bar);
        self.live.view("toolbar-view", move || match bar.now() {
            Some(toolbar) => div().w(width).child_box(Box::new(toolbar.build())),
            None => div().w(width),
        })
    }
}

impl Mounted for MountedBar {
    fn key(&self, key: Key) -> bool {
        self.bar.now().is_some_and(|toolbar| toolbar.press(key))
    }

    fn refresh(&self, _input: FormInput) {
        self.live.refresh_now();
    }
}
