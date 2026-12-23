//! The OLD inline help shape (`"text": {"en", "de"}`) is a TEMPORARY branch (`src/registry/read_inline_help.rs`). The ten installed modules that still ship it are
//! listed here; the list may only shrink. The fixtures under `tests/data/old-shape/<module>/catalog/commands.json` have the old shape of each
//! (modelled on the shape; the real files are not in this repo). When the pin wave in which all ten regenerate their `commands.json` (blueprint
//! f99a18f2) has landed, empty the list, delete the branch, the fixtures and this file (card in CHECKLIST.md).

use std::path::Path;

use fs_starter_host::registry::Registry;

/// Only ever shorter. A module leaves it when its `commands.json` is regenerated and no longer has the inline map.
const OLD_SHAPE_MODULES: [&str; 10] = [
    "person", "settings", "catalog", "capture", "event", "files", "group", "packages", "planning",
    "recipe",
];

const BRANCH: &str = "src/registry/read_inline_help.rs";

#[test]
fn the_list_never_grows() {
    assert!(
        OLD_SHAPE_MODULES.len() <= 10,
        "a new module with the old shape is not allowed"
    );
}

#[test]
fn every_listed_module_still_needs_the_inline_branch() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/old-shape");
    for module in OLD_SHAPE_MODULES {
        let json =
            std::fs::read_to_string(root.join(module).join("catalog/commands.json")).unwrap();
        assert!(
            json.contains(r#""text": {"#),
            "{module}: the fixture must have the inline map, else drop the module from the list"
        );
    }
    let mut registry = Registry::new();
    let refused = registry.load_bundled(&root).unwrap();
    assert!(refused.is_empty(), "{refused:?}");
    for module in OLD_SHAPE_MODULES {
        let entry = registry
            .entries()
            .iter()
            .find(|e| e.module == module)
            .unwrap_or_else(|| panic!("{module} not read"));
        assert_eq!(entry.help.as_ref().unwrap().de, "Alte Form, Deutsch.");
    }
}

#[test]
fn the_branch_exists_exactly_while_the_list_is_not_empty() {
    let exists = Path::new(env!("CARGO_MANIFEST_DIR")).join(BRANCH).exists();
    assert_eq!(
        exists,
        !OLD_SHAPE_MODULES.is_empty(),
        "empty the list and delete {BRANCH} together (or neither)"
    );
}
