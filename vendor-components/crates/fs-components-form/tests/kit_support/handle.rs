//! The handle with every capability.
//!
//! Pattern: Test Double – one mounted element that has all eight capabilities.

use std::sync::Arc;

use fs_components_form::capability::{
    Capabilities, ChoosesFrom, Draft, Edges, Edits, Grouping, Groups, Links, OnTimeline, Order,
    Orders, Pages, Paging, Pick, Picks, Report, Selection, ShowsMany, TimeWindow, Zoom,
};
use fs_components_form::clock::FixedClock;
use fs_components_form::component::Mounted;
use fs_components_form::form_write::{FormWrite, NoWrite};
use fs_components_form::place_info::PlaceInfo;
use fs_components_form::state::{HasState, States};
use fs_types::BasicType;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{BasicKind, ValueKind, Written};

use super::ports::{Counted, Two};

pub struct All {
    pub many: Selection,
    pub grouping: Grouping,
    pub order: Order,
    pub edges: Edges,
    pub window: TimeWindow,
    pub picks: Picks,
    pub paging: Paging,
    pub draft: Draft,
    pub states: States,
}

pub fn all(sink: Arc<dyn FormWrite>, scope: Arc<Counted>, watch: Arc<Counted>) -> All {
    let text = BasicKind::of(BasicType::Text).expect("text");
    All {
        many: Selection::new(Arc::clone(&sink), Report::new(scope, &PlaceInfo::default())),
        grouping: Grouping::new(),
        order: Order::new(Arc::clone(&sink)),
        edges: Edges::new(),
        window: TimeWindow::new(
            Arc::new(FixedClock::at_day(0)),
            vec![Zoom::parse("week").expect("word")],
            watch,
        ),
        picks: Picks::new(Pick::Many, Arc::new(Two)),
        paging: Paging::new(Arc::new(Two)),
        draft: Draft::new(Arc::new(Leaf(text)), sink),
        states: States::new(),
    }
}

pub fn plain() -> All {
    all(Arc::new(NoWrite), Arc::default(), Arc::default())
}

pub struct Leaf(pub &'static BasicKind);

impl ValueKind for Leaf {
    fn name(&self) -> &fs_types::value_kind::ValueKindName {
        self.0.name()
    }
    fn standard(&self) -> &fs_types::value_kind::StandardName {
        self.0.standard()
    }
    fn parts(&self) -> &[fs_types::value_kind::Part] {
        &[]
    }
    fn check(
        &self,
        written: &Written,
    ) -> Result<fs_types::value_kind::Canonical, fs_types::TypeProblem> {
        self.0.check(written)
    }
}

impl Mounted for All {
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities {
            shows_many: Some(self),
            groups: Some(self),
            orders: Some(self),
            links: Some(self),
            on_timeline: Some(self),
            chooses_from: Some(self),
            pages: Some(self),
            edits: Some(self),
        }
    }
}

impl HasState for All {
    fn states(&self) -> &States {
        &self.states
    }
}

macro_rules! mixin {
    ($trait:ident, $get:ident, $type:ty, $field:ident) => {
        impl $trait for All {
            fn $get(&self) -> &$type {
                &self.$field
            }
        }
    };
}
mixin!(ShowsMany, many, Selection, many);
mixin!(Groups, grouping, Grouping, grouping);
mixin!(Orders, order, Order, order);
mixin!(Links, edges, Edges, edges);
mixin!(OnTimeline, window, TimeWindow, window);
mixin!(ChoosesFrom, picks, Picks, picks);
mixin!(Pages, paging, Paging, paging);
mixin!(Edits, draft, Draft, draft);
