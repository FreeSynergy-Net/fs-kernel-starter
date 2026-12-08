//! `SystemPackaged`: the module set counts as signed only if the package manager brought it (system folder of the modules, root's, no
//! link, not writable) and the set IS what that file says. Everything else stays refused, as `Unbound` does.
//!
//! Mutants: verify returns true always; the module-name check left out; the path check left out; the comparison of the set with the
//! file left out (each turns a test red).
#![cfg(unix)]

mod support;
use support::sets::{capture, json, set};

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use fs_starter::SystemPlaces;
use fs_starter_host::registry::{
    Access, Actor, ModuleSet, Refusal, Registry, SystemPackaged, Verifier, parse,
};

fn mode(p: &Path, m: u32) {
    fs::set_permissions(p, fs::Permissions::from_mode(m)).unwrap();
}

/// `modules/capture/catalog/commands.json`; returns (guard, modules, uid).
fn world() -> (tempfile::TempDir, PathBuf, u32) {
    let tmp = tempfile::tempdir().unwrap();
    let modules = tmp.path().join("modules");
    let cat = modules.join("capture").join("catalog");
    fs::create_dir_all(&cat).unwrap();
    fs::write(cat.join("commands.json"), capture()).unwrap();
    for d in [&modules, &modules.join("capture"), &cat] {
        mode(d, 0o755);
    }
    mode(&cat.join("commands.json"), 0o644);
    let uid = fs::metadata(&modules).unwrap().uid();
    (tmp, modules, uid)
}

/// The set the file of [`world`] says: the only one that may come in.
fn genuine() -> ModuleSet {
    parse(&capture(), "capture").unwrap()
}

fn verifier(modules: &Path, uid: u32) -> SystemPackaged {
    let places = SystemPlaces::for_test(vec![modules.to_path_buf()], uid);
    SystemPackaged::for_test(places, modules.to_path_buf())
}

#[test]
fn a_clean_system_module_is_accepted_and_registered() {
    let (_t, modules, uid) = world();
    let v = verifier(&modules, uid);
    assert!(v.verify(&genuine()));
    let mut r = Registry::new();
    r.add_package(Actor::Person, genuine(), &v).unwrap();
    assert_eq!(r.entries().len(), 7);
}

#[test]
fn a_forged_set_named_like_an_installed_module_is_refused() {
    let (_t, modules, uid) = world();
    let v = verifier(&modules, uid);
    let another_command = parse(&json("capture", &["capture.task.delete"]), "capture").unwrap();
    let mut more_access = genuine();
    more_access.items[0].access = Access::Delete;
    let mut other_call = genuine();
    other_call.items[0].call = Some("y".to_owned());
    let mut other_version = genuine();
    other_version.version = "9.9.9".to_owned();
    for forged in [another_command, more_access, other_call, other_version] {
        assert!(!v.verify(&forged), "{forged:?}");
        let mut r = Registry::new();
        let why = r.add_package(Actor::Person, forged, &v).unwrap_err();
        assert_eq!(why, [Refusal::NotTrusted]);
        assert_eq!(r.entries().len(), 6);
    }
}

#[test]
fn a_user_writable_folder_a_link_and_a_wrong_owner_are_refused() {
    let (_t, modules, uid) = world();
    let file = modules.join("capture/catalog/commands.json");
    // wrong owner
    assert!(!verifier(&modules, uid.wrapping_add(1)).verify(&genuine()));
    // writable file
    mode(&file, 0o666);
    assert!(!verifier(&modules, uid).verify(&genuine()));
    mode(&file, 0o644);
    // writable catalog folder
    mode(&modules.join("capture/catalog"), 0o777);
    assert!(!verifier(&modules, uid).verify(&genuine()));
    mode(&modules.join("capture/catalog"), 0o755);
    // symlinked module folder
    symlink(modules.join("capture"), modules.join("zip")).unwrap();
    assert!(!verifier(&modules, uid).verify(&set("zip", &["zip.x"])));
    // the registry then says NotTrusted, nothing added
    let mut r = Registry::new();
    let why = r
        .add_package(
            Actor::Person,
            set("zip", &["zip.x"]),
            &verifier(&modules, uid),
        )
        .unwrap_err();
    assert_eq!(why, [Refusal::NotTrusted]);
    assert_eq!(r.entries().len(), 6);
}

#[test]
fn a_module_that_is_not_in_the_system_folder_is_refused() {
    let (t, modules, uid) = world();
    let v = verifier(&modules, uid);
    assert!(!v.verify(&set("missing", &["missing.x"])));
    // a clean module folder outside the system folder is not accepted by the module name
    let outside = t.path().join("user");
    fs::create_dir_all(outside.join("evil/catalog")).unwrap();
    for name in ["../user/evil", "..", "a/b", ""] {
        let mut forged = set("capture", &["capture.shot"]);
        forged.module = name.to_owned();
        assert!(!v.verify(&forged), "{name}");
    }
    // clean nested folders that only the name check keeps out (`.` and `a/b` are no module names)
    for (name, nested) in [(".", "catalog"), ("a/b", "a/b/catalog")] {
        let d = modules.join(nested);
        fs::create_dir_all(&d).unwrap();
        fs::write(
            d.join("commands.json"),
            capture()
                .replace("\"capture\"", &format!("{name:?}"))
                .replace("capture.", &format!("{name}.")),
        )
        .unwrap();
        let mut walk = d.clone();
        while walk != modules {
            mode(&walk, 0o755);
            walk.pop();
        }
        mode(&d.join("commands.json"), 0o644);
    }
    for (name, nested) in [(".", "catalog"), ("a/b", "a/b/catalog")] {
        let text = fs::read_to_string(modules.join(nested).join("commands.json")).unwrap();
        let said = parse(&text, name).unwrap();
        assert!(!v.verify(&said), "{name}");
    }
    // the real system folder: a test module is not there
    assert!(!SystemPackaged::new().verify(&set("no-such-module", &["no-such-module.shot"])));
}
