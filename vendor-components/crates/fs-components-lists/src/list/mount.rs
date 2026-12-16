//! The mount of the list: `Widget` and `List` for the catalog entry.
//!
//! Pattern: Template Method – `mount_model` is the one line `mount_list` (a kit row holds both paths equal, R3).

use fs_components_core::flat::{FlatCtx, MountedModel, Widget};
use fs_components_form::capability::Report;
use fs_components_form::component::ComponentRole;

use super::mounted::{MountedListView, Wiring};
use super::{List, ListComponent, ListModel, MountedList};

impl Widget for ListComponent {
    type Model = ListModel;

    fn part_roles(&self) -> &[ComponentRole] {
        Self::part_roles(self)
    }

    fn mount_model(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedModel<ListModel>> {
        self.mount_list(model, ctx)
    }
}

impl List for ListComponent {
    fn mount_list(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedList<ListModel>> {
        let report = self.scope.as_ref().map_or_else(Report::nobody, |scope| {
            Report::new(scope.clone(), &ctx.draw.place)
        });
        let wiring = Wiring {
            pages: self.pages.clone(),
            more: self.more.clone(),
            report,
            role: self.part_roles()[0].clone(),
        };
        Box::new(MountedListView::mount(model, ctx, wiring))
    }
}
