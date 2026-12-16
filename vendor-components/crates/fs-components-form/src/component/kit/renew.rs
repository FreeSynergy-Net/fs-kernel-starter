//! The renew row: every reported capability reads a new listing back and keeps its view state.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use fs_types::contract_name::CheckedName;
use fs_types::{TimeSpan, TimeSpec, TypeProblem};

use super::{CapabilityName, KitFault};
use crate::capability::{ChoosesFrom, Done, Listing, Picked, Told};
use crate::component::ItemKey;
use crate::state::HasState;

/// A6.1 and A6.2: tell `before`, select, collapse, choose and carry something, tell `after`: every reported capability
/// reads `after` back, view state survives, and telling `after` again changes nothing. Give an `after` that lacks a
/// selected item, lacks a group head and changes a span. That a `PageScope` and a `SpanWatch` are told exactly once is
/// not seen through the handle: the implementor's test counts it at its own ports.
#[must_use]
pub fn check_renew(handle: &dyn HasState, before: &Listing, after: &Listing) -> Vec<KitFault> {
    let capabilities = handle.capabilities();
    let _told = before.tell(handle);
    // the item that will vanish, if one does
    let leaving: Option<&ItemKey> = before
        .items()
        .iter()
        .find(|item| !after.items().contains(item))
        .or_else(|| before.items().first());
    if let Some(item) = leaving {
        let _told = (
            capabilities.shows_many.map(|c| c.select(item)),
            capabilities.orders.map(|c| c.lift(item)),
            capabilities.chooses_from.map(|c| c.choose(item)),
        );
    }
    if let Some(head) = before.heads().first() {
        let _told = capabilities.groups.map(|c| c.collapse(head));
    }
    let selected: Vec<ItemKey> = capabilities.shows_many.map_or_else(Vec::new, |c| {
        let mut kept = c.many().selected().0;
        kept.retain(|item| after.items().contains(item));
        kept
    });
    let collapsed = capabilities.groups.map(|c| c.grouping().keep());
    let chosen: Option<Picked> = capabilities.chooses_from.map(ChoosesFrom::chosen);

    let _told = after.tell(handle);
    let mut broken: Vec<&str> = Vec::new();
    if let Some(c) = capabilities.shows_many {
        let many = c.many();
        let current_there = many
            .current()
            .is_none_or(|item| after.items().contains(&item));
        if many.items() != after.items() || many.selected().0 != selected || !current_there {
            broken.push("shows-many");
        }
    }
    if let Some(c) = capabilities.groups {
        let grouping = c.grouping();
        let members = after
            .items()
            .iter()
            .all(|item| grouping.group_of(item).as_ref() == after.member_of().get(item));
        if grouping.heads() != after.heads() || !members || Some(grouping.keep()) != collapsed {
            broken.push("groups");
        }
    }
    if let Some(c) = capabilities.orders
        && c.order()
            .carried()
            .is_some_and(|item| !after.items().contains(&item))
    {
        broken.push("orders");
    }
    if let Some(c) = capabilities.links {
        let all = after.items().iter().all(|item| {
            let said = after
                .edges()
                .iter()
                .filter(|edge| &edge.from == item || &edge.to == item);
            c.edges().of(item).iter().eq(said)
        });
        if !all {
            broken.push("links");
        }
    }
    if let Some(c) = capabilities.on_timeline {
        let window = c.window();
        let spans = after
            .items()
            .iter()
            .all(|item| window.span_of(item).as_ref() == after.spans().get(item));
        let span = another(&window.shown());
        let went = span.is_none_or(|span| {
            c.go(&span) == Told::Yes(Done::Changed) && c.go(&span) == Told::Yes(Done::Unchanged)
        });
        if !spans || !went {
            broken.push("on-timeline");
        }
    }
    if let Some(c) = capabilities.chooses_from {
        let expected = after.chosen().cloned().or(chosen);
        if Some(c.chosen()) != expected {
            broken.push("chooses-from");
        }
    }
    let again = after.tell(handle);
    if again != Told::Yes(Done::Unchanged) {
        broken.push("listing");
    }
    broken
        .into_iter()
        .filter_map(|name| CapabilityName::parse(name).ok())
        .map(KitFault::NotRenewed)
        .collect()
}

/// A span of one day that is not `shown`.
fn another(shown: &TimeSpan) -> Option<TimeSpan> {
    let day = |text: &str| -> Result<TimeSpan, TypeProblem> {
        let at = TimeSpec::parse(text)?;
        TimeSpan::new(Some(at.clone()), Some(at), None)
    };
    [day("2000-01-01"), day("2000-01-02")]
        .into_iter()
        .flatten()
        .find(|span| span != shown)
}
