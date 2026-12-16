//! The list as the binding of the form `rows`.
//!
//! Pattern: Adapter – the ONLY place of the list that knows forms: it turns the channels of `rows` into a [`ListModel`]
//! (`ShownValue` items) and mounts the list over it. Nothing of the legacy views changes (W4).

use std::sync::Arc;

use blinc_layout::div::Div;
use fs_components_catalog::{BlockSpec, FormRef};
use fs_components_core::flat::{BindRefused, FlatCtx, FormBinding, MountedFlat, MountedForm};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::DrawCtx;
use fs_components_form::capability::Capabilities;
use fs_components_form::capability::{PageSource, Told};
use fs_components_form::component::{Component, ComponentName, Mounted, Room};
use fs_components_form::key::KeyEvent;
use fs_components_form::page_scope::PageScope;
use fs_components_form::state::{HasState, States};
use fs_types::TypeProblem;

use super::more_host::WorkerAsk;
use super::rows_model::model_of;
use super::{List, ListComponent, ListModel, MountedList};

/// Pattern: Adapter – the list over the form `rows` (the `forms` of its block). The pages and the page scope are the host's
/// (`reading`, `reporting`); a "more, please" is answered by a [`WorkerAsk`].
pub struct ListBinding {
    entry: ListComponent,
    forms: Vec<FormRef>,
}

impl ListBinding {
    /// The binding of `block` (the block `list`, or one that extends it).
    ///
    /// # Errors
    /// A [`TypeProblem`] if the entry cannot be made of the block.
    pub fn of(block: &BlockSpec) -> Result<Self, TypeProblem> {
        Ok(Self {
            entry: ListComponent::of(block)?,
            forms: block.forms.clone(),
        })
    }

    /// Where the pages of the set come from.
    #[must_use]
    pub fn reading(mut self, pages: Arc<dyn PageSource>) -> Self {
        self.entry = self.entry.reading(pages);
        self
    }

    /// The page scope the choice is reported into.
    #[must_use]
    pub fn reporting(mut self, scope: Arc<dyn PageScope>) -> Self {
        self.entry = self.entry.reporting(scope);
        self
    }
}

/// Pattern: Adapter (instance) – the mounted list with the context that reads the form again: shared with the worker that loads
/// more, so the draw thread and the worker meet in the list's own locks.
pub(super) struct Rows {
    handle: Box<dyn MountedList<ListModel>>,
    draw: DrawCtx,
}

impl Rows {
    pub(super) fn load_more(&self) -> Told {
        self.handle.load_more()
    }

    /// Read the form again and tell the list its new model; a form that does not fit leaves the list as it is.
    pub(super) fn reread(&self) -> Told {
        self.refresh(&(self.draw.reread)()).unwrap_or(Told::Nothing)
    }

    fn refresh(&self, form: &FormInput) -> Result<Told, BindRefused> {
        let model = model_of(form, &self.draw)?;
        Ok(self.handle.refresh_model(model))
    }
}

impl FormBinding for ListBinding {
    fn component(&self) -> &ComponentName {
        self.entry.name()
    }

    fn forms(&self) -> &[FormRef] {
        &self.forms
    }

    fn mount(&self, form: FormInput, ctx: FlatCtx) -> Result<Box<dyn MountedForm>, BindRefused> {
        let model = model_of(&form, &ctx.draw)?;
        let ask = Arc::new(WorkerAsk::default());
        let draw = ctx.draw.clone();
        let handle = self
            .entry
            .clone()
            .asking(ask.clone())
            .mount_list(model, ctx);
        let rows = Arc::new(Rows { handle, draw });
        ask.attach(&rows);
        Ok(Box::new(MountedRows(rows)))
    }
}

/// Pattern: Adapter (instance) – the handle of a bound list.
struct MountedRows(Arc<Rows>);

impl Mounted for MountedRows {
    /// What the list reports: the same handle, so a host reads the selection and the paging from it.
    fn capabilities(&self) -> Capabilities<'_> {
        self.0.handle.capabilities()
    }
}

impl HasState for MountedRows {
    fn states(&self) -> &States {
        self.0.handle.states()
    }
}

impl MountedFlat for MountedRows {
    fn build(&self, room: Room) -> Div {
        self.0.handle.build(room)
    }

    fn key(&self, key: KeyEvent) -> Told {
        self.0.handle.key(key)
    }
}

impl MountedForm for MountedRows {
    fn refresh_form(&self, form: FormInput) -> Result<Told, BindRefused> {
        self.0.refresh(&form)
    }
}
