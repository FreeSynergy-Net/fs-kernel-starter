//! A reference value is drawn by what may be drawn for it, never by its id: every view is mounted over one record whose channels are
//! references with the key `id-must-not-show`, in each of the three looks. No drawn text holds the id, and the views that draw a
//! channel show the look instead (so the row cannot pass by drawing nothing). No class of a node holds the id either: attributes
//! (accessible name, tooltip text kept as attribute) are `name=value` classes. Tooltips that exist only on hover are checked per view.
//! Left out: `aria-describedby`, which points at an element id and is not spoken itself (keys in element ids: kanban column menu).
//!
//! Mutants (each must turn the test red): `FieldValue::shown` gives the text of a reference; the table, the board, the sheet, the
//! tree or a lane head reads `FormRow::get` for what it draws; a new view that draws rows reads keys.
//!
//! Pattern: Conformance test over the registry `views()`.
#![cfg(feature = "views")]

use std::collections::BTreeSet;
use std::sync::Arc;

use blinc_layout::div::div;
use blinc_layout::prelude::RenderTree;
use blinc_layout::renderer::ElementType;
use fs_components::views;
use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT};
use fs_components_core::clock::FixedClock;
use fs_components_core::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow, HeadRow, Heads};
use fs_components_core::form_view::{BlincFormView, DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::referent::{ReasonWord, Referent};
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_words::Locale;

const ID: &str = "id-must-not-show";
const NAME: &str = "Ada Lovelace";
const GONE: &str = "Deleted person";
/// 2026-12-08 as days since 1970-01-01.
const TODAY: i64 = 20_795;

/// The channels of every form whose value a component may draw.
const DRAWN: &[&str] = &[
    "label",
    "title",
    "column",
    "facts",
    "assignee",
    "priority",
    "estimated",
    "description",
    "state",
    "columns",
    "summary",
    "fields",
    "preview",
    "kind",
    "time",
    "sub",
    "group",
    "lane",
    "hint",
    "value",
];

/// The attribute whose value is the id of another element, not a text.
const ID_REFERENCE: &str = "aria-describedby=";

/// The widgets that draw no value of a record: they have no records to name; `List` draws its parts through the primitives of the host catalog, which this view has not (card: the host catalog for the `list` view).
const NO_TEXT: &[&str] = &["List", "QuickAdd", "Toolbar"];

fn input(form: &str, look: &Referent) -> FormInput {
    let mut pairs: Vec<(&str, &str)> = DRAWN.iter().map(|c| (*c, ID)).collect();
    pairs.extend([
        ("start", "2026-12-08"),
        ("end", "2026-12-09"),
        ("done", "false"),
        ("order", "1"),
        ("basic", "reference"),
    ]);
    let mut row = FormRow::of("urn:x:a", &pairs);
    for channel in DRAWN {
        row = row.referring(channel, look);
    }
    let field = |name: &str| FieldInfo::new(name, "field-reference");
    let channels = ["facts", "columns", "fields", "assignee", "state"]
        .iter()
        .map(|c| ChannelInfo {
            name: (*c).to_owned(),
            fields: vec![field(c)],
            choices: Vec::new(),
        })
        .collect();
    let head = HeadRow::new(ID, ID).referring(look.clone());
    FormInput {
        form: form.to_owned(),
        rows: vec![row],
        channels,
        may: Vec::new(),
        load: Load::Ready,
        heads: form
            .starts_with("cards-in-columns")
            .then(|| Heads::Rows(vec![head])),
    }
}

/// Every text of the drawn tree, and every class (attributes included) of its nodes.
fn drawn(view: &dyn BlincFormView, data: FormInput) -> (Vec<String>, Vec<Arc<str>>) {
    let again = data.clone();
    let say = |key: &str| match key {
        "ref-gone" => GONE.to_owned(),
        other => other.to_owned(),
    };
    let ctx = DrawCtx::new(
        PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(say),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(move || again.clone()),
    )
    .with_clock(Arc::new(FixedClock::at_day(TODAY)));
    let mounted = view.mount(data, ctx);
    let page = div()
        .id("page")
        .w(1600.0)
        .h(900.0)
        .child(mounted.build(1600.0, 900.0));
    let mut tree = RenderTree::from_element(&page);
    tree.compute_layout(1600.0, 900.0);
    tree.process_pending_subtree_rebuilds_routed(None);
    let texts = tree
        .iter_nodes()
        .filter_map(|(_, node)| match &node.element_type {
            ElementType::Text(t) => Some(t.content.clone()),
            ElementType::StyledText(t) => Some(t.content.clone()),
            _ => None,
        })
        .collect();
    let registry = tree.element_registry();
    let classes = tree
        .iter_nodes()
        .filter_map(|(id, _)| registry.get_classes(id))
        .flatten()
        .collect();
    (texts, classes)
}

#[test]
fn a_reference_is_never_drawn_by_its_id() {
    start();
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads");
    let gone = ReasonWord::parse("ref-gone").expect("a word id");
    let looks = [
        (Referent::named(NAME), NAME),
        (Referent::Waiting, "…"),
        (Referent::Withheld(gone), GONE),
    ];
    let mut silent = BTreeSet::new();
    for view in views() {
        let widget = view.widget();
        let forms: BTreeSet<&str> = catalog
            .iter()
            .filter(|b| b.widget.as_deref() == Some(widget))
            .flat_map(|b| &b.forms)
            .map(fs_components_catalog::FormRef::name)
            .collect();
        assert!(!forms.is_empty(), "{widget}: no block names it");
        for (look, words) in &looks {
            let mut shows = false;
            for form in &forms {
                let (texts, classes) = drawn(&*view, input(&format!("{form}@1.1.0"), look));
                for class in classes.iter().filter(|c| !c.starts_with(ID_REFERENCE)) {
                    assert!(
                        !class.contains(ID),
                        "{widget} ({form}, {words}): the id is in the class {class:?}"
                    );
                }
                for text in &texts {
                    assert!(
                        !text.contains(ID),
                        "{widget} ({form}, {words}): draws the id in {text:?}"
                    );
                }
                shows |= texts.iter().any(|t| t.contains(words));
            }
            if !shows {
                silent.insert(widget.to_owned());
            }
        }
    }
    let expected: BTreeSet<String> = NO_TEXT.iter().map(|w| (*w).to_owned()).collect();
    assert_eq!(silent, expected, "left: the views that show no look at all");
}

/// The globals of the toolkit, once.
fn start() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        blinc_theme::ThemeState::init(
            fs_components_render::host_theme_bundle(),
            blinc_theme::ColorScheme::Light,
        );
        blinc_core::BlincContextState::init(
            blinc_core::reactive::global_graph(),
            Arc::new(std::sync::Mutex::new(blinc_core::HookState::new())),
            Arc::new(std::sync::atomic::AtomicBool::new(false)),
        );
        blinc_layout::init_text_measurer();
    });
}
