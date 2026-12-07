//! The frontend places of the one link: what is read, what is refused (the test folder plays the system level).
//!
//! Pattern: Fixture (a temporary folder as the system level; one test per border).

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::PathBuf;

use fs_components_words::Locale;
use fs_forms_run::LayoutLink;
use fs_starter::SystemPlaces;

use super::Layouts;

struct System {
    top: tempfile::TempDir,
    places: SystemPlaces,
}

impl System {
    fn new() -> Self {
        let top = tempfile::tempdir().unwrap();
        let owner = fs::metadata(top.path()).unwrap().uid();
        let places = SystemPlaces::for_test(vec![top.path().to_path_buf()], owner);
        let s = Self { top, places };
        s.dir("programs/tasks/forms");
        s.write(
            "programs/tasks/scaffold.toml",
            &System::data("scaffold.toml"),
        );
        s
    }

    fn data(file: &str) -> String {
        let from = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/fs-tasks/");
        fs::read_to_string(format!("{from}{file}")).unwrap()
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.top.path().join(rel)
    }

    fn dir(&self, rel: &str) {
        fs::create_dir_all(self.path(rel)).unwrap();
        // not the umask of the machine decides: no part is writable by others
        let mut at = self.path(rel);
        while at != self.top.path() {
            mode(&at, 0o755);
            at.pop();
        }
    }

    fn write(&self, rel: &str, text: &str) {
        fs::write(self.path(rel), text).unwrap();
    }

    fn frontend(&self, at: &str) {
        self.dir(&format!("{at}/forms"));
        self.write(
            &format!("{at}/forms/board.toml"),
            &Self::data("forms/board.toml"),
        );
    }

    fn of(&self, rel: &str) -> Result<Layouts, String> {
        Layouts::of(&self.path(rel), &self.places)
    }

    fn refused(&self, why: &str) {
        assert_eq!(
            self.of("programs/tasks").unwrap_err(),
            format!("frontend-place-refused: tasks ({why})")
        );
    }
}

fn mode(path: &std::path::Path, bits: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(bits)).unwrap();
}

#[test]
fn the_layout_is_read_from_the_frontend_place_and_it_wins_over_the_program_folder() {
    let s = System::new();
    s.frontend("frontends/tasks");
    let got = s.of("programs/tasks").unwrap();
    assert_eq!(got.places(), [s.path("frontends/tasks")]);
    let read = got.link("en").load("", "board").unwrap();
    assert_eq!(read.file, s.path("frontends/tasks/forms/board.toml"));
    // the program has its own copy too: the place still wins
    s.write("programs/tasks/forms/board.toml", "broken");
    assert!(got.link("en").resolve("", "board").is_ok());
}

#[test]
fn without_a_frontend_package_there_is_no_place_and_a_person_gets_the_next_step() {
    let s = System::new();
    let got = s.of("programs/tasks").unwrap();
    assert_eq!(got.places(), Vec::<PathBuf>::new());
    let error = got.link("en").resolve("", "board").unwrap_err();
    assert!(error.to_string().contains("layout-missing"), "{error}");
    for (tag, begins) in [
        ("en", "The frontend of tasks"),
        ("de", "Das Frontend von tasks"),
    ] {
        let said = got
            .no_frontend(&error, &Locale::parse(tag).unwrap())
            .unwrap();
        assert!(said.starts_with(begins), "{said}");
        assert!(
            said.ends_with("sudo dnf install 'fs-frontend(tasks)'"),
            "{said}"
        );
    }
}

#[test]
fn a_description_outside_the_system_level_gets_no_place_and_no_sentence() {
    let s = System::new();
    s.frontend("frontends/tasks");
    s.dir("home/tasks");
    s.write("home/tasks/scaffold.toml", &System::data("scaffold.toml"));
    let got = s.of("home/tasks").unwrap();
    assert_eq!(got.places(), Vec::<PathBuf>::new());
    let error = got.link("en").resolve("", "board").unwrap_err();
    assert_eq!(got.no_frontend(&error, &Locale::english()), None);
}

#[test]
fn a_place_or_its_forms_folder_that_others_can_write_is_refused() {
    for rel in ["frontends", "frontends/tasks", "frontends/tasks/forms"] {
        let s = System::new();
        s.frontend("frontends/tasks");
        mode(&s.path(rel), 0o777);
        s.refused("writable");
    }
}

#[test]
fn a_link_as_the_place_on_the_way_or_as_its_forms_folder_is_refused() {
    for rel in ["frontends/tasks", "frontends", "frontends/tasks/forms"] {
        let s = System::new();
        s.frontend("frontends/tasks");
        let aside = s.path("aside");
        fs::rename(s.path(rel), &aside).unwrap();
        symlink(&aside, s.path(rel)).unwrap();
        s.refused("symlink");
    }
    // a link to nothing is not "no frontend package"
    let s = System::new();
    s.dir("frontends");
    symlink(s.path("gone"), s.path("frontends/tasks")).unwrap();
    s.refused("symlink");
}

#[test]
fn a_place_of_another_owner_is_refused() {
    let s = System::new();
    s.frontend("frontends/tasks");
    let other = fs::metadata(s.top.path()).unwrap().uid() + 1;
    let places = SystemPlaces::for_test(vec![s.top.path().to_path_buf()], other);
    let e = Layouts::of(&s.path("programs/tasks"), &places).unwrap_err();
    assert_eq!(e, "frontend-place-refused: tasks (wrong-owner)");
}

#[test]
fn dots_in_the_program_name_never_lead_out() {
    let s = System::new();
    s.frontend("frontends/tasks");
    for rel in [
        "programs/..",
        "programs/tasks/..",
        "programs/../tasks",
        "programs/.x",
    ] {
        let places = s.of(rel).map(|l| l.places().to_vec());
        assert!(
            !matches!(&places, Ok(p) if !p.is_empty()),
            "{rel}: {places:?}"
        );
    }
    // the name inside scaffold.toml does not choose the place: only the folder name does
    let text = System::data("scaffold.toml").replace("name = \"tasks\"", "name = \"../x\"");
    s.write("programs/tasks/scaffold.toml", &text);
    assert_eq!(
        s.of("programs/tasks").unwrap().places(),
        [s.path("frontends/tasks")]
    );
}
