//! A sheet module (catalog key `host`) is served by the host program: rows of the order, with a fake `fs-object-host` script in a
//! made-up system place. Unix only (the fake is a shell script).
//!
//! Pattern: Fixture (a made-up system root with `bin/` and `modules/<name>/`) + counter-proof (a module without `host` is as before).
//!
//! Mutants (by hand, one at a time): m1 skip the symlink check -> `a_link_...`; m2 accept any version -> `an_older_host_...`;
//! m3 take the program name from the catalog -> `a_sheet_module_is_started_as_the_host_...`; m4 spawn without checking -> the
//! refusal rows (`a_missing_host_...`, `a_link_...`, `garbage_...`); m5 ignore the key `host` -> the start row and `both_...`.

use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fs_rpc::ServerStarter;
use fs_starter::SystemPlaces;

use super::answer::Limits;
use super::hosted_home::HostSeat;
use super::known::Known;
use super::range::Version;
use super::service::{parts, socket_of};

struct Seat {
    root: tempfile::TempDir,
    seat: HostSeat,
}

impl Seat {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("bin")).unwrap();
        let me = std::fs::metadata(root.path()).unwrap().uid();
        let places = SystemPlaces::for_test(vec![root.path().to_path_buf()], me);
        let seat = HostSeat {
            places,
            bin_dir: Some(root.path().join("bin")),
        };
        Self { root, seat }
    }

    fn out(&self) -> PathBuf {
        self.root.path().join("args.txt")
    }

    /// A fake host that says `says` for `--version` (exit `code`) and writes its words to `args.txt` otherwise.
    fn host(&self, says: &str, code: i32) -> PathBuf {
        let file = self.root.path().join("bin").join("fs-object-host");
        let script = format!(
            "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then if [ -n \"$CARGO_MANIFEST_DIR\" ] || [ \"$PATH\" != \"/usr/bin:/bin\" ]; then echo \"fs-object-host 0.0.1\"; else echo \"{says}\"; fi; exit {code}; fi\necho \"$@\" > {}\n",
            self.out().display()
        );
        std::fs::write(&file, script).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        file
    }

    /// The folder `modules/task` with `commands.json` = `catalog` (`None`: a file `service`, no catalog key).
    fn module(&self, catalog: &str, with_service: bool) -> PathBuf {
        let folder = self.root.path().join("modules").join("task");
        std::fs::create_dir_all(folder.join("catalog")).unwrap();
        std::fs::write(folder.join("catalog").join("commands.json"), catalog).unwrap();
        if with_service {
            let f = folder.join("service");
            std::fs::write(&f, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        folder
    }

    fn known(&self, folder: &Path) -> Known {
        let v = Version::new(0, 1, 0);
        Known::in_folder_seen("task", v.clone(), v, folder, true, &self.seat).unwrap()
    }
}

fn host_key(need: &str) -> String {
    format!(r#"{{"module":"task","host":"{need}","commands":[]}}"#)
}

#[test]
fn a_sheet_module_is_started_as_the_host_with_its_name_and_its_folder() {
    let s = Seat::new();
    s.host("fs-object-host 0.4.0", 0);
    let folder = s.module(&host_key(">= 0.1"), false);
    let known = s.known(&folder);
    let (exe, _, starter) = parts(&known, &Limits::default()).expect("the host is found");
    assert_eq!(exe, s.root.path().join("bin/fs-object-host"));
    starter.start().unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    let got = loop {
        if let Ok(t) = std::fs::read_to_string(s.out())
            && t.ends_with('\n')
        {
            break t;
        }
        assert!(Instant::now() < until, "the host was not started");
        std::thread::sleep(Duration::from_millis(10));
    };
    let want = format!(
        "--module task --modules {}\n",
        folder.parent().unwrap().display()
    );
    assert_eq!(got, want);
    assert_eq!(
        socket_of("task").unwrap(),
        fs_rpc::default_socket("task").unwrap()
    );
}

#[test]
fn a_missing_host_is_named() {
    let s = Seat::new();
    let known = s.known(&s.module(&host_key(">= 0.1"), false));
    assert_eq!(known.service(), Err("host-missing"));
    assert!(parts(&known, &Limits::default()).is_err());
    assert!(!s.out().exists(), "nothing was started");
}

#[test]
fn an_older_host_is_named_and_a_newer_or_equal_one_is_taken() {
    let s = Seat::new();
    s.host("fs-object-host 0.3.9", 0);
    let known = s.known(&s.module(&host_key(">= 0.4"), false));
    assert_eq!(known.service(), Err("host-too-old"));
    let s = Seat::new();
    s.host("fs-object-host 0.4.0", 0);
    assert!(
        s.known(&s.module(&host_key(">= 0.4"), false))
            .service()
            .is_ok()
    );
}

#[test]
fn a_host_that_does_not_say_its_version_properly_is_unreadable() {
    for (says, code) in [("fs-object-host 0.9.0", 1), ("no version here", 0), ("", 0)] {
        let s = Seat::new();
        s.host(says, code);
        let known = s.known(&s.module(&host_key(">= 0.1"), false));
        assert_eq!(known.service(), Err("host-unreadable"), "{says:?} {code}");
    }
}

#[test]
fn a_link_as_the_host_is_refused_and_nothing_is_started() {
    let s = Seat::new();
    let real = s.host("fs-object-host 0.9.0", 0);
    let elsewhere = s.root.path().join("real-host");
    std::fs::rename(&real, &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &real).unwrap();
    let known = s.known(&s.module(&host_key(">= 0.1"), false));
    assert_eq!(known.service(), Err("symlink"));
    assert!(parts(&known, &Limits::default()).is_err());
    assert!(!s.out().exists());
}

#[test]
fn a_host_outside_the_system_places_is_refused() {
    let mut s = Seat::new();
    s.host("fs-object-host 0.9.0", 0);
    let other = tempfile::tempdir().unwrap();
    let me = std::fs::metadata(other.path()).unwrap().uid();
    // the places know only `other`: the folder of the host is outside them
    s.seat.places = SystemPlaces::for_test(vec![other.path().to_path_buf()], me);
    let folder = s.module(&host_key(">= 0.1"), false);
    let v = Version::new(0, 1, 0);
    // bundled: only the host file is asked for a system place here
    let known = Known::in_folder_seen("task", v.clone(), v, &folder, false, &s.seat).unwrap();
    assert_eq!(known.service(), Err("not-system"));
    assert!(!s.out().exists());
}

#[test]
fn garbage_in_the_host_key_is_unreadable_never_a_start() {
    for bad in [
        r#""fs-object-host""#,
        r#"">= x""#,
        r#""0.4""#,
        r#""^0.4""#,
        "7",
        "null",
    ] {
        let s = Seat::new();
        s.host("fs-object-host 0.9.0", 0);
        let catalog = format!(r#"{{"module":"task","host":{bad},"commands":[]}}"#);
        let known = s.known(&s.module(&catalog, false));
        assert_eq!(known.service(), Err("host-unreadable"), "{bad}");
        assert!(!s.out().exists());
    }
}

#[test]
fn a_module_without_the_key_keeps_its_own_service_and_the_word_serve() {
    let s = Seat::new();
    s.host("fs-object-host 0.9.0", 0);
    let folder = s.module(r#"{"module":"task","commands":[]}"#, true);
    let v = Version::new(0, 1, 0);
    // bundled (not packaged): the file itself is not asked for a system place, as before
    let known = Known::in_folder_seen("task", v.clone(), v, &folder, false, &s.seat).unwrap();
    assert_eq!(known.service(), Ok(folder.join("service")));
    assert_eq!(known.start_args(), vec![std::ffi::OsString::from("serve")]);
}

#[test]
fn a_module_with_the_key_and_a_service_file_is_refused_as_ambiguous() {
    let s = Seat::new();
    s.host("fs-object-host 0.9.0", 0);
    let known = s.known(&s.module(&host_key(">= 0.1"), true));
    assert_eq!(known.service(), Err("host-and-service"));
    assert!(!s.out().exists());
}

#[test]
fn the_version_question_does_not_see_the_environment_of_the_starter() {
    // cargo sets CARGO_MANIFEST_DIR in this process; the fake says 0.0.1 when it sees it or another PATH than the fixed one
    let s = Seat::new();
    s.host("fs-object-host 0.9.0", 0);
    let known = s.known(&s.module(&host_key(">= 0.4"), false));
    assert!(known.service().is_ok());
}

#[test]
fn a_packaged_module_folder_outside_the_system_places_is_refused_and_nothing_is_started() {
    let s = Seat::new();
    s.host("fs-object-host 0.9.0", 0);
    let other = Seat::new();
    let folder = other.module(&host_key(">= 0.1"), false);
    let known = s.known(&folder); // `s` knows only its own root
    assert_eq!(known.service(), Err("folder-not-system"));
    assert!(parts(&known, &Limits::default()).is_err());
    assert!(!s.out().exists());
}

#[test]
fn a_symlinked_module_folder_is_refused() {
    let s = Seat::new();
    s.host("fs-object-host 0.9.0", 0);
    let real = s.module(&host_key(">= 0.1"), false);
    let link = s.root.path().join("modules").join("linked");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    assert_eq!(s.known(&link).service(), Err("symlink"));
}
