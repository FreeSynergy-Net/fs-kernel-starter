//! Proves: a window start with a folder of modules (`--modules DIR`, `--only-modules DIR`) is over the modules of DIR, read the way
//! `--check-system` reads them, and the start without the word is over what the build registered.
//!
//! Pattern: none - tests (fake modules folders in temp folders).

use super::*;
use std::path::{Path, PathBuf};

use crate::sources::ModuleSource;

/// The set of a module of this name (one command; the registry reads only this file of the folder).
fn put(folder: &Path, name: &str) {
    let catalog = folder.join(name).join("catalog");
    std::fs::create_dir_all(&catalog).unwrap();
    std::fs::write(
        catalog.join("commands.json"),
        format!(
            r#"{{"module":"{name}","version":"0.1.0","contract_version":"0.1.0","contract":"{name}","scope":"own-contract","commands":[{{"id":"{name}.task.create","call":"x","capability":"task.create","access":"write","help":{{"topic":"add","text":{{"en":"e","de":"d"}}}}}}]}}"#
        ),
    )
    .unwrap();
}

/// A made-up system place whose modules folder holds the module `name` (owned by the person who runs the test).
fn system_with(name: &str) -> (tempfile::TempDir, SystemPlaces) {
    let root = tempfile::tempdir().unwrap();
    put(&root.path().join("modules"), name);
    #[cfg(unix)]
    let places = {
        use std::os::unix::fs::MetadataExt;
        let me = std::fs::metadata(root.path()).unwrap().uid();
        SystemPlaces::for_test(vec![root.path().to_path_buf()], me)
    };
    #[cfg(windows)]
    let places = SystemPlaces::for_test_as_user(vec![root.path().to_path_buf()]);
    (root, places)
}

fn names(sources: &StarterSources) -> Vec<String> {
    let mut names: Vec<String> = sources
        .modules()
        .known()
        .iter()
        .map(|k| k.name.clone())
        .collect();
    names.sort();
    names
}

#[test]
fn a_window_with_a_folder_attaches_exactly_its_modules_and_no_system_module() {
    let bundled = tempfile::tempdir().unwrap();
    put(bundled.path(), "alpha");
    put(bundled.path(), "beta");
    let (_root, places) = system_with("gamma");
    let named = ModulesDir::replacing(bundled.path());
    let got = sources_of(&Registered::default(), &places, None, Some(&named));
    assert_eq!(names(&got), ["alpha", "beta"]);
}

#[test]
fn the_adding_word_reads_the_folder_beside_the_system_folder() {
    let bundled = tempfile::tempdir().unwrap();
    put(bundled.path(), "alpha");
    let (_root, places) = system_with("gamma");
    let named = ModulesDir::adding(bundled.path());
    let got = sources_of(&Registered::default(), &places, None, Some(&named));
    assert!(
        names(&got).contains(&"alpha".to_owned()),
        "{:?}",
        names(&got)
    );
}

/// A source of modules that is not the folder of the person (what a build registers).
struct BuildModules(PathBuf);

impl ModuleSource for BuildModules {
    fn modules(&self, places: &SystemPlaces) -> Modules {
        Modules::in_folders(places, &ModulesDir::replacing(&self.0).folders(None))
    }
}

#[test]
fn without_the_word_the_registered_modules_are_used_and_with_it_they_are_not() {
    let (_root, places) = system_with("gamma");
    let build = tempfile::tempdir().unwrap();
    put(build.path(), "delta");
    let registered = Registered {
        modules: std::sync::Arc::new(BuildModules(build.path().to_path_buf())),
        ..Registered::default()
    };
    let got = sources_of(&registered, &places, None, None);
    assert_eq!(names(&got), ["delta"]);
    let bundled = tempfile::tempdir().unwrap();
    put(bundled.path(), "alpha");
    let named = ModulesDir::replacing(bundled.path());
    let got = sources_of(&registered, &places, None, Some(&named));
    assert_eq!(names(&got), ["alpha"]);
}
