//! The key `mark = "drawn"` of the contract and what the components do are the same: every view is mounted over one record that is
//! an AI; the ones that draw the mark are exactly the ones whose block says so.
//!
//! Mutants (each must turn the test red): the tree, the tiles, the select or the people list leave the mark out.
//!
//! Pattern: Conformance test over the registry `views()`.
#![cfg(feature = "views")]

use std::collections::BTreeSet;
use std::sync::Arc;

use blinc_layout::div::div;
use blinc_layout::prelude::RenderTree;
use fs_components::views;
use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT, MarkRule};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::{BlincFormView, DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_words::Locale;

fn input(form: &str, mark: &str) -> FormInput {
    FormInput {
        form: form.to_owned(),
        rows: vec![FormRow::of(
            "urn:x:a",
            &[("label", "Helper"), ("title", "Helper"), ("mark", mark)],
        )],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// The marks of the view over one record: those inside a row of the people list, and the others.
fn marks_of(view: &dyn BlincFormView, form: &str, mark: &str) -> (usize, usize) {
    let data = input(form, mark);
    let again = data.clone();
    let ctx = DrawCtx::new(
        PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(str::to_owned),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(move || again.clone()),
    );
    let mounted = view.mount(data, ctx);
    let page = div()
        .id("page")
        .w(800.0)
        .h(600.0)
        .child(mounted.build(800.0, 600.0));
    let mut tree = RenderTree::from_element(&page);
    tree.compute_layout(800.0, 600.0);
    tree.process_pending_subtree_rebuilds_routed(None);
    let registry = tree.element_registry();
    let root = tree.query_by_id("page").expect("the page");
    let marks = |from| {
        registry
            .get_descendants(from)
            .into_iter()
            .filter(|node| registry.has_class(*node, "fs-actor-mark"))
            .count()
    };
    let in_rows = registry
        .get_descendants(root)
        .into_iter()
        .filter(|node| registry.has_class(*node, "fs-contact-row"))
        .map(marks)
        .sum::<usize>();
    (in_rows, marks(root) - in_rows)
}

fn shows_mark(view: &dyn BlincFormView, form: &str, mark: &str) -> bool {
    marks_of(view, form, mark) != (0, 0)
}

#[test]
fn a_view_draws_the_mark_exactly_when_its_block_says_so() {
    start();
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads");
    let said: BTreeSet<String> = catalog
        .iter()
        .filter(|b| b.mark == MarkRule::Drawn)
        .map(|b| {
            b.widget
                .clone()
                .expect("a block that draws has a component")
        })
        .collect();
    let forms = [
        "rows@1.0.0",
        "tree@1.0.0",
        "tiles@1.1.0",
        "single-record@1.2.0",
    ];
    let draws: BTreeSet<String> = views()
        .iter()
        .filter(|view| {
            let widget = view.widget();
            // a view is only given the forms its block names
            catalog
                .iter()
                .filter(|b| b.widget.as_deref() == Some(widget))
                .flat_map(|b| &b.forms)
                .filter_map(|f| forms.iter().find(|t| t.split('@').next() == Some(f.name())))
                .any(|form| {
                    assert!(
                        !shows_mark(&***view, form, ""),
                        "{widget}: a mark from nothing"
                    );
                    shows_mark(&***view, form, "core.ai")
                })
        })
        .map(|view| view.widget().to_owned())
        .collect();
    assert_eq!(
        draws, said,
        "left: the views that draw it; right: the blocks with `mark = \"drawn\"`"
    );
}

/// The block `contact-row` is the ROW: the workbench also draws the sheet of a person, which must not stand in for the list.
///
/// Mutants (each must turn the test red): the row of the people list leaves the mark out; the sheet of the person does.
#[test]
fn the_people_list_marks_the_row_itself_and_the_sheet() {
    start();
    let view = views()
        .into_iter()
        .find(|v| v.widget() == "PeopleWidget")
        .expect("the people view");
    let (in_rows, elsewhere) = marks_of(&*view, "rows@1.0.0", "core.ai");
    assert_eq!((in_rows, elsewhere), (1, 1), "(in the row, in the sheet)");
    assert_eq!(marks_of(&*view, "rows@1.0.0", ""), (0, 0));
}

/// The globals of the toolkit, once for both tests.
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
