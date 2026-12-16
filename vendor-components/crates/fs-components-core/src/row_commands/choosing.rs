//! `ChoosingRows`: the rows of a list that also say which record the reader chose.
//!
//! Pattern: Decorator over [`RowEvents`] – `activate` and `menu` go on unchanged to the wrapped events; the choice goes to the
//! [`PageScope`] under the name of the place, so every list (grid, table, tree) reports it the same way and keeps none itself.

use std::sync::Arc;

use super::{FireRow, RowEvents};
use crate::answer::Reason;
use crate::form_read::{FormInput, FormRow};
use crate::form_view::DrawCtx;
use crate::page_scope::PageScope;
use crate::states::Load;

/// Row events that report the chosen record to the page. Cheap to clone.
#[derive(Clone)]
pub struct ChoosingRows {
    scope: Arc<dyn PageScope>,
    name: String,
    inner: Arc<dyn RowEvents>,
}

impl ChoosingRows {
    /// `inner`, with the choice kept in `scope` under `name`.
    pub fn new(
        scope: Arc<dyn PageScope>,
        name: impl Into<String>,
        inner: Arc<dyn RowEvents>,
    ) -> Self {
        Self {
            scope,
            name: name.into(),
            inner,
        }
    }

    /// What a list of a form needs: the gestures of the window ([`FireRow::in_window`]) and the choice in the scope of its place.
    pub fn in_window(ctx: &DrawCtx) -> Self {
        Self::new(
            Arc::clone(&ctx.scope),
            ctx.place.scope_name(),
            Arc::new(FireRow::in_window(ctx)),
        )
    }

    /// New data came: a chosen record that was among `before` and is gone now is no choice any more. A record this list never showed
    /// is left alone (another list of the page may have chosen it), and so is everything while the source is read or failed.
    pub fn drop_removed(&self, before: &[FormRow], now: &FormInput) {
        if matches!(now.load, Load::Loading | Load::Failed(_)) {
            return;
        }
        let Some(chosen) = self.scope.chosen(&self.name) else {
            return;
        };
        let has = |rows: &[FormRow]| rows.iter().any(|r| r.key == chosen);
        if has(before) && !has(&now.rows) {
            self.scope.choose(&self.name, None);
        }
    }
}

impl RowEvents for ChoosingRows {
    fn choose(&self, key: &str) {
        self.scope.choose(&self.name, Some(key));
        self.inner.choose(key);
    }

    fn is_chosen(&self, key: &str) -> bool {
        self.scope.chosen(&self.name).as_deref() == Some(key)
    }

    fn allowed(&self, trigger: &str, key: &str) -> Result<(), Reason> {
        self.inner.allowed(trigger, key)
    }

    fn activate(&self, key: &str) -> Result<(), Reason> {
        self.inner.activate(key)
    }

    fn activate_from(&self, key: &str, origin: &str) -> Result<(), Reason> {
        self.inner.activate_from(key, origin)
    }

    fn menu(&self, key: &str, at: (f32, f32)) -> Result<(), Reason> {
        self.inner.menu(key, at)
    }

    fn menu_from(&self, key: &str, origin: &str, at: (f32, f32)) -> Result<(), Reason> {
        self.inner.menu_from(key, origin, at)
    }

    fn refused(&self, key: &str, reason: &Reason) {
        self.inner.refused(key, reason);
    }
}
