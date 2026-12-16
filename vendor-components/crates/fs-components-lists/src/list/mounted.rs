//! One mounted list.
//!
//! Pattern: Composite (instance) – the handle IS selection and paging: the known keys (`Selection`), the pages (`Paging`), the
//! states and the window. What it knows (the keys of the host's `Listing`) is kept apart from what it draws (the window).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::flat::{FlatCtx, MountedFlat, MountedModel};
use fs_components_form::capability::{
    Capabilities, PageSource, Pages, Paging, Report, Selection, ShowsMany, Told,
};
use fs_components_form::component::{ComponentRole, Mounted, Room};
use fs_components_form::key::KeyEvent;
use fs_components_form::state::{HasState, States};

use super::more::{EndRule, MoreAsked};
use super::window::Window;
use super::{ListShaped, draw};

/// What a mount is made of besides the model: its sources and ports, all from the host.
pub(super) struct Wiring {
    pub(super) pages: Arc<dyn PageSource>,
    pub(super) more: Arc<dyn MoreAsked>,
    pub(super) report: Report,
    pub(super) role: ComponentRole,
}

/// Pattern: Composite (instance) – a mounted list over the model `M` (a kind with more facts holds a `ListModel`).
pub(super) struct MountedListView<M: ListShaped + Send + 'static> {
    model: Mutex<M>,
    many: Selection,
    paging: Paging,
    states: States,
    window: Window,
    end: EndRule,
    ctx: FlatCtx,
    role: ComponentRole,
}

impl<M: ListShaped + Send + 'static> MountedListView<M> {
    /// Mount over `model`: construct empty, then tell the first listing (A6.1).
    pub(super) fn mount(model: M, ctx: FlatCtx, wiring: Wiring) -> Self {
        let mounted = Self {
            many: Selection::new(Arc::clone(&ctx.draw.write), wiring.report),
            paging: Paging::new(wiring.pages),
            states: States::new(),
            window: Window::default(),
            end: EndRule::new(wiring.more),
            ctx,
            role: wiring.role,
            model: Mutex::new(model),
        };
        let _told = mounted.model().listing().tell(&mounted);
        mounted
    }

    fn model(&self) -> std::sync::MutexGuard<'_, M> {
        self.model.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<M: ListShaped + Send + 'static> Mounted for MountedListView<M> {
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities {
            shows_many: Some(self),
            pages: Some(self),
            ..Capabilities::NONE
        }
    }
}

impl<M: ListShaped + Send + 'static> HasState for MountedListView<M> {
    fn states(&self) -> &States {
        &self.states
    }
}

impl<M: ListShaped + Send + 'static> ShowsMany for MountedListView<M> {
    fn many(&self) -> &Selection {
        &self.many
    }
}

impl<M: ListShaped + Send + 'static> Pages for MountedListView<M> {
    fn paging(&self) -> &Paging {
        &self.paging
    }
}

impl<M: ListShaped + Send + 'static> MountedFlat for MountedListView<M> {
    /// The rows of the window; when the window reaches the last known item the host is told "more, please" (once per state of
    /// the loading). Nothing is read here.
    fn build(&self, room: Room) -> Div {
        let model = self.model();
        let list = model.list();
        let items = list.items();
        let current = self.many.current();
        let at = current
            .as_ref()
            .and_then(|key| items.iter().position(|item| item.key() == key));
        let shown = self.window.range(room, items.len(), at);
        if shown.end >= items.len() {
            let _told = self.end.reached(&self.paging);
        }
        let mut column = div().class("fs-list").attr("role", "list");
        for item in &items[shown] {
            let is_current = current.as_ref() == Some(item.key());
            column = column.child(draw::row(
                &self.ctx,
                &self.role,
                list.parts(),
                item,
                is_current,
                room,
            ));
        }
        column
    }

    fn key(&self, key: KeyEvent) -> Told {
        self.many.key(key)
    }
}

impl<M: ListShaped + Send + 'static> MountedModel<M> for MountedListView<M> {
    /// The model after a change: its keys are told to the selection (current and selection stay where the keys stay).
    fn refresh_model(&self, model: M) -> Told {
        let listing = model.listing();
        *self.model() = model;
        listing.tell(self)
    }
}
