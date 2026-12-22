//! The plan picks the way; counting fakes stand for the ways of a build with more than one.
//!
//! Pattern: none - tests of the opening by the plan (`ways.rs`).

use std::sync::{Arc, Mutex};

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::{Keyed, LINKED, LinkPlan, PROCESS, Registry, Reply, Way};

use super::{every_part_has_a_way, open_part};
use crate::sources::opening::Opening;

type Calls = Arc<Mutex<Vec<String>>>;

/// A way that notes `<word> <part>` and opens, or refuses.
struct Fake(&'static str, Calls, bool);

impl Keyed for Fake {
    fn key(&self) -> &str {
        self.0
    }
}

impl Way<str> for Fake {
    fn open<'a>(&'a self, part: &'a str) -> Reply<'a, Box<str>> {
        self.1.lock().unwrap().push(format!("{} {part}", self.0));
        Box::pin(async move {
            if self.2 {
                Ok(self.0.into())
            } else {
                Err(Refusal::from_wire("not-linked-in", 502, part, None))
            }
        })
    }
}

fn build(words: &[(&'static str, bool)]) -> (Registry<dyn Way<str>>, Calls) {
    let calls = Calls::default();
    let mut ways: Registry<dyn Way<str>> = Registry::new();
    for (word, opens) in words {
        ways.register(Box::new(Fake(word, Arc::clone(&calls), *opens)))
            .unwrap();
    }
    (ways, calls)
}

#[test]
fn without_a_value_every_part_is_opened_by_process() {
    let (ways, calls) = build(&[(LINKED, true), (PROCESS, true)]);
    for part in ["person", "planning"] {
        open_part(&LinkPlan::default(), part, &ways, &Opening::default()).unwrap();
    }
    assert_eq!(
        *calls.lock().unwrap(),
        ["process person", "process planning"]
    );
}

#[test]
fn a_named_part_takes_its_own_line_and_the_rest_the_star() {
    let (ways, calls) = build(&[(LINKED, true), (PROCESS, true)]);
    let plan = LinkPlan::read("*=process person=linked scene=linked").unwrap();
    every_part_has_a_way(&plan, ["person", "planning"], &ways).unwrap();
    for part in ["person", "planning"] {
        open_part(&plan, part, &ways, &Opening::default()).unwrap();
    }
    assert_eq!(
        *calls.lock().unwrap(),
        ["linked person", "process planning"]
    );
}

#[test]
fn a_part_without_a_way_is_found_before_anything_is_opened() {
    let (ways, calls) = build(&[(PROCESS, true)]);
    let plan = LinkPlan::read("planning=linked").unwrap();
    let no = every_part_has_a_way(&plan, ["person", "planning"], &ways).unwrap_err();
    assert_eq!(no.code, "host-notice-data-unreachable");
    let line = crate::sources::line(&no);
    assert!(
        line.contains("no-link-way") && line.contains("planning"),
        "{line}"
    );
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn the_second_way_is_not_tried_after_the_first_failed() {
    let (ways, calls) = build(&[(LINKED, false), (PROCESS, true)]);
    let plan = LinkPlan::read("*=linked,process").unwrap();
    let no = open_part(&plan, "person", &ways, &Opening::default()).unwrap_err();
    assert!(crate::sources::line(&no).contains("not-linked-in"));
    assert_eq!(*calls.lock().unwrap(), ["linked person"]);
}

/// A part no maker is linked for has no way through `linked`: the host treats the settings service of such a build as not there.
#[cfg(feature = "linked")]
#[test]
fn a_part_without_a_maker_is_absent_in_a_linked_build() {
    use fs_kernel_interfaces::object::Registry as Makers;
    use fs_rpc::{CatalogFile, Made, Maker, Start};

    struct Only;
    impl Keyed for Only {
        fn key(&self) -> &'static str {
            "person"
        }
    }
    impl Maker for Only {
        fn needs(&self) -> &[&str] {
            &[]
        }
        fn catalog(&self) -> &'static [CatalogFile] {
            &[]
        }
        fn make(
            &self,
            _: Start,
        ) -> futures::future::LocalBoxFuture<'_, std::io::Result<Box<dyn Made>>> {
            Box::pin(async { Err(std::io::ErrorKind::Other.into()) })
        }
    }

    let mut makers: Makers<dyn Maker> = Makers::new();
    makers.register(Box::new(Only)).unwrap();
    let linked = crate::sources::LinkedModules::new("person", |key| key.into(), makers).unwrap();
    let sources = crate::sources::StarterSources::new(
        crate::sources::Modules::load(
            std::path::Path::new("/nonexistent"),
            std::path::Path::new("/nonexistent"),
            &crate::registry::SystemPackaged::in_places(&fs_starter::SystemPlaces::standard()),
        ),
        crate::sources::Limits::default(),
    )
    .registered(&crate::Registered::default().linked(linked))
    .linked_by(LinkPlan::read("*=linked").unwrap());
    sources.reaches("person").unwrap();
    let no = sources.reaches("settings").unwrap_err();
    assert!(crate::sources::line(&no).contains("no-link-way"), "{no:?}");
}
