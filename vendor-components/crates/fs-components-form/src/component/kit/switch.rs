//! The view rows: a switch of component keeps the shared view state, and what is reported is what is implemented.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use super::KitFault;
use crate::capability::Capabilities;
use crate::component::{Mounted, ViewState};

/// The shared view state of each reported capability, in field order.
fn kept(capabilities: &Capabilities<'_>) -> [Option<ViewState>; 8] {
    [
        capabilities.shows_many.map(|c| c.many().keep()),
        capabilities.groups.map(|c| c.grouping().keep()),
        capabilities.orders.map(|c| c.order().keep()),
        capabilities.links.map(|c| c.edges().keep()),
        capabilities.on_timeline.map(|c| c.window().keep()),
        capabilities.chooses_from.map(|c| c.picks().keep()),
        capabilities.pages.map(|c| c.paging().keep()),
        capabilities.edits.map(|c| c.draft().keep()),
    ]
}

/// Hand each reported capability what was kept for it.
fn take_over(capabilities: &Capabilities<'_>, views: &[Option<ViewState>; 8]) {
    let [many, groups, orders, links, window, picks, paging, draft] = views;
    let _told = (
        capabilities
            .shows_many
            .zip(many.as_ref())
            .map(|(c, v)| c.many().take_over(v)),
        capabilities
            .groups
            .zip(groups.as_ref())
            .map(|(c, v)| c.grouping().take_over(v)),
        capabilities
            .orders
            .zip(orders.as_ref())
            .map(|(c, v)| c.order().take_over(v)),
        capabilities
            .links
            .zip(links.as_ref())
            .map(|(c, v)| c.edges().take_over(v)),
        capabilities
            .on_timeline
            .zip(window.as_ref())
            .map(|(c, v)| c.window().take_over(v)),
        capabilities
            .chooses_from
            .zip(picks.as_ref())
            .map(|(c, v)| c.picks().take_over(v)),
        capabilities
            .pages
            .zip(paging.as_ref())
            .map(|(c, v)| c.paging().take_over(v)),
        capabilities
            .edits
            .zip(draft.as_ref())
            .map(|(c, v)| c.draft().take_over(v)),
    );
}

/// A2.5: `first` has a set view state; after handing it to `other` and on to `back` (the first component again) it is the
/// same at every step. What a component in between does not have is carried past it; what only `first` parks comes back
/// to `back`.
#[must_use]
pub fn check_switch(first: &dyn Mounted, other: &dyn Mounted, back: &dyn Mounted) -> Vec<KitFault> {
    let carried = kept(&first.capabilities());
    let parked = first.parked();
    let mut faults = Vec::new();
    for next in [other, back] {
        let capabilities = next.capabilities();
        take_over(&capabilities, &carried);
        let lost = kept(&capabilities)
            .iter()
            .zip(&carried)
            .any(|(now, was)| matches!((now, was), (Some(now), Some(was)) if now != was));
        if lost {
            faults.push(KitFault::ViewChanged);
        }
    }
    let _told = back.unpark(&parked);
    if back.parked() != parked {
        faults.push(KitFault::ViewChanged);
    }
    faults
}

/// Every capability trait the element implements is reported by it, nothing else: `implemented` is filled by the test with
/// one entry per trait the type implements.
#[must_use]
pub fn check_capabilities(element: &dyn Mounted, implemented: &Capabilities<'_>) -> Vec<KitFault> {
    let reported = |c: &Capabilities<'_>| kept_names(c);
    if reported(&element.capabilities()) == reported(implemented) {
        Vec::new()
    } else {
        vec![KitFault::CapabilitiesWrong]
    }
}

/// Which of the eight are there.
fn kept_names(c: &Capabilities<'_>) -> [bool; 8] {
    [
        c.shows_many.is_some(),
        c.groups.is_some(),
        c.orders.is_some(),
        c.links.is_some(),
        c.on_timeline.is_some(),
        c.chooses_from.is_some(),
        c.pages.is_some(),
        c.edits.is_some(),
    ]
}
