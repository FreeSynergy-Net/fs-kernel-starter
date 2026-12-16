//! The owner of a window decides what the settings window is served (review A6), with real installed package files: the helpers are the
//! ones of `app_settings.rs` (a temp folder as the one system place; one `catalog/settings.toml` per package).
use std::fs;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind, ThemeName};
use fs_settings::OwnerKind;
use fs_starter::SystemPlaces;
use fs_starter_host::app_settings::AppSettings;

fn registry() -> MemoryRegistry {
    let soft = ThemeName::parse("soft").expect("theme name");
    MemoryRegistry::new(Origin::System).with(ThemeKind::Style, &soft, "css")
}

/// A temp folder as the one system place (owned by the user who runs the test), and the places that trust it.
#[cfg(unix)]
fn places() -> (tempfile::TempDir, SystemPlaces) {
    use std::os::unix::fs::MetadataExt;
    let top = tempfile::tempdir().unwrap();
    let owner = fs::metadata(top.path()).unwrap().uid();
    let places = SystemPlaces::for_test(vec![top.path().to_path_buf()], owner);
    (top, places)
}
#[cfg(windows)]
fn places() -> (tempfile::TempDir, SystemPlaces) {
    // a folder only Administrators may touch: a plain temp folder is writable by others
    let top = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let out = std::process::Command::new("icacls")
        .arg(top.path())
        .args(["/inheritance:r", "/grant:r", "*S-1-5-32-544:(OI)(CI)F"])
        .output()
        .expect("icacls runs");
    assert!(out.status.success(), "icacls: {out:?}");
    let places = SystemPlaces::for_test_as_user(vec![top.path().to_path_buf()]);
    (top, places)
}

fn plan_file(owner: &str) -> String {
    format!(
        "version = \"0.1\"\n[[setting]]\nowner = \"{owner}\"\nkey = \"{owner}.show\"\ngroup = \"look\"\n[setting.schema]\ntype = \"boolean\"\ndefault = true\n"
    )
}

fn write(root: &std::path::Path, name: &str, text: &str) {
    let d = root.join(name).join("catalog");
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("settings.toml"), text).unwrap();
}

/// A6 with installed package files: the window of `tasks` is served exactly `program.tasks.*` (not nobody, not all), fs-settings (package
/// `settings`) everything, a window with no known owner nothing. (Mutants "program -> nobody" and "program -> all" are red.)
#[test]
fn the_owner_of_a_window_decides_what_it_is_served() {
    let (top, places) = places();
    let programs = top.path().join("programs");
    write(&programs, "tasks", &plan_file("program.tasks"));
    write(&programs, "tasks-extra", &plan_file("program.tasks-extra"));
    let a = std::sync::Arc::new(
        AppSettings::gather(
            &registry(),
            &places,
            &[(OwnerKind::Program, programs.as_path())],
        )
        .expect("gathers"),
    );
    let keys = |program: Option<&str>| -> Vec<String> {
        let v = fs_starter_host::settings_window::owner_ask(a.clone(), program).ask();
        let mut k: Vec<String> = v
            .groups()
            .iter()
            .flat_map(|g| g.entries().iter().map(|e| e.key().as_str().to_owned()))
            .collect();
        k.sort();
        k
    };
    assert_eq!(keys(Some("tasks")), ["program.tasks.show"]);
    assert_eq!(keys(None), Vec::<String>::new());
    let all = keys(Some("settings"));
    for k in [
        "program.tasks.show",
        "program.tasks-extra.show",
        "fs.mcp.enabled",
    ] {
        assert!(all.iter().any(|x| x == k), "{k} in {all:?}");
    }
}
