//! The Scaffold data the starter package installs for all programs (G-1, G-2): `packaging/prepare-scaffold.sh` takes it from the
//! pinned crates, the assets put it where `fs-settings` says the framework and the themes are, and the settings module, reading
//! exactly these files, finds the style and the frontend setting and offers the built-in styles.
//!
//! Pattern: Contract test (package layout against the reader of the settings module).

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::Command;

use fs_setting_service::{Declarations, Log, Packages};
use fs_settings::{CatalogPlace, OwnerKind};
use fs_trusted_path::{Owner, SystemPlaces, Trust};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Copies `from` to `to` with the rights a package has, whatever the umask is.
fn install(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).unwrap();
        fs::set_permissions(to, fs::Permissions::from_mode(0o755)).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            install(&entry.path(), &to.join(entry.file_name()));
        }
    } else {
        fs::copy(from, to).unwrap();
        fs::set_permissions(to, fs::Permissions::from_mode(0o644)).unwrap();
    }
}

#[test]
fn the_module_finds_the_style_and_the_frontend_in_what_the_package_installs() {
    let ran = Command::new("bash")
        .arg(format!("{ROOT}/packaging/prepare-scaffold.sh"))
        .status()
        .unwrap();
    assert!(ran.success());
    let top = tempfile::tempdir().unwrap();
    let (programs, scaffold, themes) = (
        top.path().join("programs"),
        top.path().join("scaffold"),
        top.path().join("themes"),
    );
    fs::create_dir_all(&programs).unwrap();
    fs::set_permissions(&programs, fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(top.path(), fs::Permissions::from_mode(0o755)).unwrap();
    install(Path::new(&format!("{ROOT}/packaging/scaffold")), &scaffold);
    install(
        Path::new(&format!("{ROOT}/packaging/themes/styles")),
        &themes,
    );
    let owner = fs::metadata(top.path()).unwrap().uid();
    let trust = Trust::for_test(vec![Owner::uid(owner)]);
    let places = SystemPlaces::for_test(vec![top.path().to_path_buf()], trust);
    let source = Packages::within(places, &programs)
        .unwrap()
        .with_root(OwnerKind::Framework, &scaffold)
        .unwrap()
        .with_root(OwnerKind::Theme, &themes)
        .unwrap();
    let mut all = Declarations::new();
    all.register(Box::new(source)).unwrap();
    let declared = all.by_owner(&Log::to(|line| eprintln!("{line}")));
    let offered = |key: &str| -> Option<Vec<String>> {
        declared
            .iter()
            .flat_map(|(_, own)| own.iter())
            .find(|d| d.key.as_str() == key)
            .map(|d| d.kind.choices().unwrap_or_default().to_vec())
    };
    assert!(offered("fs.shell.frontend").is_some());
    let styles = offered("fs.look.style").expect("fs.look.style is declared");
    for built_in in ["admin", "apple", "craft", "simple", "windows"] {
        assert!(
            styles.iter().any(|s| s == built_in),
            "{built_in}: {styles:?}"
        );
    }
}

#[test]
fn the_packages_install_the_scaffold_data_where_it_is_read() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let manifest: toml::Table = text.parse().unwrap();
    let catalog = format!(
        "{}/{}",
        CatalogPlace::of(OwnerKind::Framework).root(),
        CatalogPlace::FILE
    );
    let styles = format!("{}/", CatalogPlace::of(OwnerKind::Theme).root());
    let rpm: Vec<(&str, &str)> = manifest["package"]["metadata"]["generate-rpm"]["assets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| (a["source"].as_str().unwrap(), a["dest"].as_str().unwrap()))
        .collect();
    assert!(rpm.contains(&("packaging/scaffold/catalog/settings.toml", catalog.as_str())));
    assert!(rpm.contains(&("packaging/themes/styles/*/theme.toml", styles.as_str())));
    let deb: Vec<(&str, &str)> = manifest["package"]["metadata"]["deb"]["assets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| (a[0].as_str().unwrap(), a[1].as_str().unwrap()))
        .collect();
    let folder = catalog
        .trim_start_matches('/')
        .trim_end_matches("settings.toml");
    assert!(deb.contains(&("../../packaging/scaffold/catalog/settings.toml", folder)));
    assert!(deb.contains(&(
        "../../packaging/themes/styles/*/theme.toml",
        styles.trim_start_matches('/')
    )));
}
