//! The key `reports = ["choice"]` of the contract and what the components do are the same, so no host keeps a list of block names.
//! Every view is mounted over a page that has chosen a record, and the record then leaves the source: a component that reports a
//! choice takes it back or moves it (`ChoosingRows::drop_removed`, the `after-removal` of `select`); any other leaves it alone.
//! A second look at the sources catches a list that uses `ChoosingRows` and forgets the removed record.
//!
//! Pattern: Conformance test over the registry `views()`.
#![cfg(feature = "views")]

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use fs_components::views;
use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::{DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_words::Locale;

fn keyed_widgets() -> BTreeSet<String> {
    BlockCatalog::read(CONTRACT, BLOCK_FILES)
        .expect("the contract reads")
        .iter()
        .filter(|b| b.reports_choice())
        .map(|b| {
            b.widget
                .clone()
                .expect("a block that reports has a component")
        })
        .collect()
}

fn input(keys: &[&str]) -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: keys
            .iter()
            .map(|k| FormRow::of(k, &[("label", k), ("title", k)]))
            .collect(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

#[test]
fn a_view_reports_a_choice_exactly_when_its_block_says_so() {
    let reporting: BTreeSet<String> = views()
        .iter()
        .filter(|view| {
            let page = MemoryScope::default();
            let place = PlaceInfo::default();
            page.choose(place.scope_name(), Some("urn:x:a"));
            let ctx = DrawCtx::new(
                place.clone(),
                (StyleId::Admin, false),
                Arc::new(str::to_owned),
                Locale::english(),
                Arc::new(NoWrite),
                Arc::new(|| input(&["urn:x:b"])),
            )
            .with_page_scope(Arc::new(page.clone()));
            let mounted = view.mount(input(&["urn:x:a", "urn:x:b"]), ctx);
            mounted.refresh(input(&["urn:x:b"]));
            page.chosen(place.scope_name()).as_deref() != Some("urn:x:a")
        })
        .map(|view| view.widget().to_owned())
        .collect();
    assert_eq!(
        reporting,
        keyed_widgets(),
        "left: the views that report a choice; right: the blocks with `reports = [\"choice\"]`"
    );
}

/// Every source file that wires `ChoosingRows` to a window, with the widget it declares.
fn wired(dir: &Path, found: &mut Vec<(String, Option<String>)>) {
    for entry in std::fs::read_dir(dir).expect("a source folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            wired(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).expect("a source file");
            if text.contains("ChoosingRows::in_window(") {
                let widget = text
                    .split_once("pub const WIDGET: &str = \"")
                    .and_then(|(_, rest)| rest.split_once('"'))
                    .map(|(name, _)| name.to_owned());
                found.push((path.display().to_string(), widget));
            }
        }
    }
}

#[test]
fn every_list_that_wires_choosing_rows_has_the_key() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(crates).expect("crates/") {
        let src = entry.expect("an entry").path().join("src");
        if src.is_dir()
            && !src
                .parent()
                .is_some_and(|p| p.ends_with("fs-components-core"))
        {
            wired(&src, &mut found);
        }
    }
    assert!(!found.is_empty(), "the search finds the lists");
    let keyed = keyed_widgets();
    for (file, widget) in found {
        assert!(
            widget.as_ref().is_some_and(|w| keyed.contains(w)),
            "{file} reports a choice (widget {widget:?}): its block needs `reports = [\"choice\"]`"
        );
    }
}
