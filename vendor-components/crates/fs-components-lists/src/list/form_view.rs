//! The block `list` as a [`FormView`] of the form `rows`: the same binding the old views read through ([`ListBinding`]), mounted with
//! the page scope of the window, so the list reports its choice as its block says (`reports = ["choice"]`).
//!
//! The values of the parts are drawn by the primitives the host's catalog chooses; a view made with [`View::default`] has none yet
//! ([`NoPrimitives`]: the parts stay unrendered), the host gives its catalog with [`View::drawing`].
//!
//! Pattern: Adapter (form in, [`ListBinding`] mounted, the handle behind [`BlincMounted`]) + Null Object ([`NoPrimitives`]).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT};
use fs_components_core::flat::{FlatCtx, FormBinding, MountedForm, ValueOnFlat};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::keys::{Key, KeyEvent};
use fs_components_core::row_commands::ChoosingRows;
use fs_components_form::component::{ChooseComponent, ComponentChoice, ComponentRole, Room};
use fs_components_form::state::Reason;
use fs_types::value_kind::ValueKindName;

use super::ListBinding;

/// The widget this view is (`widget` of the block `list`).
pub const WIDGET: &str = "List";

/// Pattern: Null Object – no primitives: every part stays unrendered.
struct NoPrimitives;

impl ChooseComponent<dyn ValueOnFlat> for NoPrimitives {
    fn choose(&self, _k: &ValueKindName, _r: &ComponentRole) -> ComponentChoice<dyn ValueOnFlat> {
        ComponentChoice::Unrendered(Reason::no_say())
    }
}

/// The view of the block `list`.
#[derive(Clone)]
pub struct View {
    primitives: Arc<dyn ChooseComponent<dyn ValueOnFlat>>,
}

impl Default for View {
    fn default() -> Self {
        Self::drawing(Arc::new(NoPrimitives))
    }
}

impl View {
    /// A view whose parts are drawn by the primitives `catalog` chooses.
    #[must_use]
    pub fn drawing(catalog: Arc<dyn ChooseComponent<dyn ValueOnFlat>>) -> Self {
        Self {
            primitives: catalog,
        }
    }
}

impl FormView for View {
    fn widget(&self) -> &'static str {
        WIDGET
    }
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let rows = input.rows.clone();
        let flat = FlatCtx {
            draw: ctx.clone(),
            components: self.primitives.clone(),
        };
        let mounted = binding(&ctx)
            .and_then(|b| b.mount(input, flat).ok())
            .map(Mutex::new);
        Box::new(MountedView {
            list: mounted,
            ctx,
            rows: Mutex::new(rows),
        })
    }
}

/// The binding of the block `list`, reporting into the page scope of `ctx`; none if the contract has no such block.
fn binding(ctx: &DrawCtx) -> Option<ListBinding> {
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).ok()?;
    let block = catalog.block("list")?;
    ListBinding::of(block)
        .ok()
        .map(|b| b.reporting(ctx.scope.clone()))
}

/// The handle of the bound list; a form the binding refused leaves it empty (nothing is drawn, no key is taken).
struct MountedView {
    list: Option<Mutex<Box<dyn MountedForm>>>,
    ctx: DrawCtx,
    rows: Mutex<Vec<FormRow>>,
}

impl MountedView {
    fn with<T>(&self, then: impl FnOnce(&dyn MountedForm) -> T) -> Option<T> {
        let held = self.list.as_ref()?;
        let guard = held.lock().unwrap_or_else(PoisonError::into_inner);
        Some(then(guard.as_ref()))
    }
}

impl BlincMounted for MountedView {
    fn build(&self, width: f32, height: f32) -> Div {
        self.with(|m| m.build(Room { width, height }))
            .unwrap_or_else(div)
    }
}

impl Mounted for MountedView {
    fn refresh(&self, input: FormInput) {
        // a form the binding refuses leaves the list as it was
        let _ = self.with(|m| m.refresh_form(input.clone()));
        let before = std::mem::replace(
            &mut *self.rows.lock().unwrap_or_else(PoisonError::into_inner),
            input.rows.clone(),
        );
        // told outside the locks: whoever hears the choice may draw this list at once
        ChoosingRows::in_window(&self.ctx).drop_removed(&before, &input);
    }

    fn key(&self, key: Key) -> bool {
        self.with(|m| {
            !matches!(
                m.key(KeyEvent::new(key)),
                fs_components_form::capability::Told::Nothing
            )
        })
        .unwrap_or(false)
    }
}
