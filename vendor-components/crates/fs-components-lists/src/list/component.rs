//! The block `list` of the catalog on the component base.
//!
//! Pattern: Factory (catalog entry) – the entry is made from the block of the contract, so its name and its command slots are
//! read, not written a second time. The mount is the next package (W2); this entry only says what the list IS.

use std::sync::Arc;

use fs_components_catalog::{BlockSpec, SlotKind};
use fs_components_core::flat::FlatComponent;
use fs_components_form::capability::PageSource;
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Family, Serves,
};
use fs_components_form::page_scope::PageScope;
use fs_types::KindKey;
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::{MoreAsked, NoPages, NobodyAsked};

/// The role of the parts a list asks the primitives for (ADR 0066 §4): the value of one part in a row.
const PART_ROLE: &str = "cell";

/// Pattern: Factory (catalog entry) – the `list` component: a [`Widget`](fs_components_core::flat::Widget) kind of the 2D
/// family. It serves no single value (it draws a set; the single values are drawn by the primitives it asks for in the role of
/// [`part_roles`](Self::part_roles)) and can send the command slots its block accepts.
#[derive(Clone)]
pub struct ListComponent {
    name: ComponentName,
    commands: Vec<CommandSlot>,
    roles: Vec<ComponentRole>,
    has: Vec<KindKey>,
    pub(super) pages: Arc<dyn PageSource>,
    pub(super) more: Arc<dyn MoreAsked>,
    pub(super) scope: Option<Arc<dyn PageScope>>,
}

impl ListComponent {
    /// The entry of `block` (the block `list` of the contract; a kind that extends the list passes its own block).
    ///
    /// # Errors
    /// A [`TypeProblem`] if the block name or a command slot breaks the word rule (a contract word cannot).
    pub fn of(block: &BlockSpec) -> Result<Self, TypeProblem> {
        let commands = block
            .accepts
            .iter()
            .filter(|slot| slot.kind == SlotKind::Command)
            .map(|slot| CommandSlot::parse(&slot.name))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            name: ComponentName::parse(&block.name)?,
            commands,
            roles: vec![ComponentRole::parse(PART_ROLE)?],
            has: block.has.clone(),
            pages: Arc::new(NoPages),
            more: Arc::new(NobodyAsked),
            scope: None,
        })
    }

    /// The capabilities its block declares (`has`); a kit row compares them with what the handle reports.
    #[must_use]
    pub fn declares(&self) -> &[KindKey] {
        &self.has
    }

    /// Where the pages of the set come from (default: none, one empty last page).
    #[must_use]
    pub fn reading(mut self, pages: Arc<dyn PageSource>) -> Self {
        self.pages = pages;
        self
    }

    /// Who is told "more, please" at the end of the window (default: nobody).
    #[must_use]
    pub fn asking(mut self, more: Arc<dyn MoreAsked>) -> Self {
        self.more = more;
        self
    }

    /// The page scope the choice is reported into (default: nobody).
    #[must_use]
    pub fn reporting(mut self, scope: Arc<dyn PageScope>) -> Self {
        self.scope = Some(scope);
        self
    }

    /// The roles it asks primitives for, so the catalog can prove there are no gaps before the first drawing.
    #[must_use]
    pub fn part_roles(&self) -> &[ComponentRole] {
        &self.roles
    }
}

impl Component for ListComponent {
    fn name(&self) -> &ComponentName {
        &self.name
    }

    fn families(&self) -> &[Family] {
        &[Family::Flat]
    }

    fn serves(&self) -> &[Serves] {
        &[]
    }

    fn commands(&self) -> &[CommandSlot] {
        &self.commands
    }
}

impl FlatComponent for ListComponent {}
