//! `when-input` on the component base (CV-3): mounted as a value, it reports `Edits`, types into the shared draft and
//! answers the problem from the value kind.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use blinc_core::reactive::global_graph;
use blinc_core::{BlincContextState, HookState};
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::ElementBuilder;
use fs_components_core::flat::{FlatCtx, ValueOnFlat};
use fs_components_fields::Look;
use fs_components_form::capability::{Done, DraftAt, Told};
use fs_components_form::component::{
    ChooseComponent, Component, ComponentChoice, ComponentRole, Content, Room, ShownValue,
};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::DrawCtx;
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_form::place_info::PlaceInfo;
use fs_components_form::state::{Allowed, Aspect, HasState, Reason};
use fs_components_primitives::FIELD_FONT_CLASS;
use fs_components_styles::StyleId;
use fs_components_when::{Day, MonthEvents, MonthSetup, SmallMonth, WhenComponent, WhenSetup};
use fs_components_words::Locale;
use fs_kernel_decision::Ruling;
use fs_types::BasicType;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{BasicKind, ValueKind, ValueKindName, Written};

/// A month that draws nothing (the popover is not opened here).
#[derive(Clone)]
struct NoMonth;

impl SmallMonth for NoMonth {
    const KEYBOARD_ID: &'static str = "no-month";
    fn open(_setup: MonthSetup<'_>, _events: Arc<dyn MonthEvents>) -> Self {
        Self
    }
    fn go_to(&self, _day: Day) {}
    fn redraw(&self) {}
    fn element(&self, _width: f32, _height: f32) -> Div {
        div()
    }
}

/// A catalog that renders nothing inside (a time input has no inner values).
struct NoInner;

impl ChooseComponent<dyn ValueOnFlat> for NoInner {
    fn choose(
        &self,
        _kind: &ValueKindName,
        _role: &ComponentRole,
    ) -> ComponentChoice<dyn ValueOnFlat> {
        ComponentChoice::Unrendered(Reason::no_say())
    }
}

fn ctx() -> FlatCtx {
    FlatCtx {
        draw: DrawCtx::new(
            PlaceInfo::default(),
            (StyleId::Admin, false),
            Arc::new(str::to_owned),
            Locale::english(),
            Arc::new(NoWrite),
            Arc::new(|| FormInput {
                form: "rows@1.0.0".to_owned(),
                rows: Vec::new(),
                channels: Vec::new(),
                may: Vec::new(),
                load: Load::Ready,
                heads: None,
            }),
        ),
        components: Arc::new(NoInner),
    }
}

fn date(text: &str) -> ShownValue {
    let kind = BasicKind::of(BasicType::Date).expect("a leaf for date");
    ShownValue {
        kind: kind.name().clone(),
        content: Content::Leaf(kind.check(&Written::new(text)).expect("a date")),
    }
}

fn component() -> WhenComponent<NoMonth> {
    WhenComponent::new(WhenSetup::new("when", Look::new(StyleId::Admin, false)))
        .expect("contract words")
}

#[test]
fn serves_every_kind_of_time_as_input() {
    let made = component();
    assert_eq!(made.name().as_str(), "when-input");
    let kinds: Vec<_> = made.serves().iter().map(|s| s.kind.clone()).collect();
    for basic in [
        BasicType::Date,
        BasicType::DateTime,
        BasicType::LocalDateTime,
        BasicType::Time,
    ] {
        assert!(
            kinds.contains(&ValueKindName::basic(basic).expect("named")),
            "{basic:?}"
        );
    }
    assert!(
        made.serves()
            .iter()
            .all(|s| s.role == ComponentRole::parse("input").expect("word"))
    );
}

#[test]
fn mounted_reports_edits_and_types_into_the_draft() {
    let mounted = component().mount_value(date("2026-12-09"), ctx());
    let edits = mounted.capabilities().edits.expect("edits reported");
    assert!(mounted.capabilities().shows_many.is_none());
    let at = DraftAt::default();
    assert_eq!(
        edits.type_in(&at, &Written::new("2026-12-10")),
        Told::Yes(Done::Changed)
    );
    assert_eq!(
        edits.type_in(&at, &Written::new("2026-12-10")),
        Told::Yes(Done::Unchanged)
    );
    assert!(edits.draft().problem(&at).is_none());
    let _ = edits.type_in(&at, &Written::new("not a day"));
    assert!(
        edits.draft().problem(&at).is_some(),
        "the value kind says what is wrong"
    );
    assert_eq!(
        mounted.refresh(date("2026-12-11")),
        Told::Yes(Done::Changed)
    );
    assert!(
        edits.draft().kept(&at).is_none(),
        "a refresh drops the draft"
    );
}

#[test]
fn a_kind_that_is_not_time_is_never_checked_as_text() {
    let kind = BasicKind::of(BasicType::Text).expect("a leaf for text");
    let value = ShownValue {
        kind: kind.name().clone(),
        content: Content::Missing,
    };
    let mounted = component().mount_value(value, ctx());
    let edits = mounted.capabilities().edits.expect("edits reported");
    let at = DraftAt::default();
    let _ = edits.type_in(&at, &Written::new("any words"));
    assert!(edits.draft().problem(&at).is_some());
}

/// Whether an element of the built tree carries `class`.
fn has(element: &dyn ElementBuilder, class: &str) -> bool {
    element.element_classes().iter().any(|c| &**c == class)
        || element
            .children_builders()
            .iter()
            .any(|child| has(child.as_ref(), class))
}

fn window() {
    blinc_theme::ThemeState::init(
        fs_components_render::host_theme_bundle(),
        blinc_theme::ColorScheme::Light,
    );
    if !BlincContextState::is_initialized() {
        BlincContextState::init(
            global_graph(),
            Arc::new(Mutex::new(HookState::new())),
            Arc::new(AtomicBool::new(false)),
        );
    }
}

#[test]
fn the_input_is_drawn_only_while_the_value_may_be_written() {
    window();
    let room = Room {
        width: 300.0,
        height: 100.0,
    };
    let allow = |mounted: &dyn HasState, aspect| {
        let _ = mounted.tell(aspect, Ruling::Yes(Allowed));
    };
    let mounted = component().mount_value(date("2026-12-09"), ctx());
    let input = |built: &Div| has(built, FIELD_FONT_CLASS);

    let untold = mounted.build(room);
    assert!(untold.children_builders().is_empty(), "hidden: nothing");

    allow(&*mounted, Aspect::Show);
    allow(&*mounted, Aspect::Use);
    let read = mounted.build(room);
    assert!(has(&read, "fs-when-readonly") && !input(&read));

    allow(&*mounted, Aspect::Write);
    assert!(input(&mounted.build(room)));

    let withheld = ShownValue {
        content: Content::Withheld(Reason::no_say()),
        ..date("2026-12-09")
    };
    let _ = mounted.refresh(withheld);
    let built = mounted.build(room);
    assert!(has(&built, "fs-when-withheld") && !input(&built));
}
