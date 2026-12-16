//! Drawing the rows of the window.
//!
//! Pattern: Facade – turns known items into elements; each single value is drawn by the primitive the catalog chooses for its
//! kind in the role `cell`, never by the list.

use blinc_layout::div::{Div, div};
use fs_components_core::flat::FlatCtx;
use fs_components_form::component::{
    ComponentChoice, ComponentRole, Content, Room, ShownPart, ShownValue,
};

use super::{ListItem, PartSpec};

/// The cell of one part: the primitive of its kind, or nothing drawn when no one renders the kind.
fn cell(ctx: &FlatCtx, role: &ComponentRole, spec: &PartSpec, part: &ShownPart, room: Room) -> Div {
    let drawn = match ctx.components.choose(spec.kind(), role) {
        ComponentChoice::Own(c) | ComponentChoice::Stopgap(c) => Some(c),
        ComponentChoice::Unknown { fallback, .. } => Some(fallback),
        ComponentChoice::Unrendered(_) => None,
    };
    let inner = drawn.map_or_else(div, |c| {
        c.mount_value(part.value.clone(), ctx.clone()).build(room)
    });
    div().class("fs-list-cell").child(inner)
}

/// The part of `value` the spec names, if the value is a whole that has it.
fn part_of<'a>(value: &'a ShownValue, spec: &PartSpec) -> Option<&'a ShownPart> {
    match &value.content {
        Content::Whole(parts) => parts.iter().find(|p| &p.name == spec.part()),
        _ => None,
    }
}

/// One row: the cells of the parts, in the order of the specs. `current` marks the keyboard line.
pub(super) fn row(
    ctx: &FlatCtx,
    role: &ComponentRole,
    specs: &[PartSpec],
    item: &ListItem,
    current: bool,
    room: Room,
) -> Div {
    let mut line = div()
        .class("fs-list-row")
        .attr("data-key", item.key().as_text())
        .attr("aria-current", if current { "true" } else { "false" });
    for spec in specs {
        if let Some(part) = part_of(item.value(), spec) {
            line = line.child(cell(ctx, role, spec, part, room));
        }
    }
    line
}
