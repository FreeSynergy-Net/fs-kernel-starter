//! The mediator of a `ref:` field against a made-up door that models the seat it was opened on.
//!
//! Pattern: Characterization test of the mediator (Fake door: the seat is fixed when the door is made, like the connection of the host).

use std::cell::RefCell;

use super::*;
use crate::sources::admission::DeclaredModules;

/// The seat the door was made on: fixed for its whole life (no call can change it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Person,
    Bot,
}

struct Door {
    seat: Held,
    reach: bool,
    refuses: bool,
    record_known: bool,
    /// Every call that arrived, with the seat it arrived on.
    calls: RefCell<Vec<(String, Held)>>,
}

impl Door {
    fn on(seat: Held) -> Self {
        Self {
            seat,
            reach: true,
            refuses: false,
            record_known: true,
            calls: RefCell::default(),
        }
    }

    fn said(&self) -> Vec<String> {
        self.calls.borrow().iter().map(|(c, _)| c.clone()).collect()
    }
}

fn listed(key: &str, id: &str) -> Listed {
    Listed {
        key: key.to_owned(),
        action: Action {
            command: CommandId::new(id),
            label: TextKey::new(format!("{id}.label")),
            access: None,
        },
    }
}

impl RecordDoor for Door {
    fn reaches(&self, module: &ModuleName) -> bool {
        self.calls
            .borrow_mut()
            .push((format!("reaches {module}"), self.seat));
        self.reach
    }

    fn read(
        &self,
        module: &ModuleName,
        of: &TargetType,
        record: &RecordId,
    ) -> Result<Option<ReferredRecord>, Coded> {
        self.calls.borrow_mut().push((
            format!("may {module} {} {}", of.as_str(), record.as_str()),
            self.seat,
        ));
        if self.refuses {
            return Err(Coded::new("form-source-forbidden"));
        }
        if !self.record_known {
            return Ok(None);
        }
        // the module's door: a bot gets nothing; a person gets what the module's rules say (and a key the module never listed)
        let may = match self.seat {
            Held::Bot => Vec::new(),
            Held::Person => vec!["package.install".to_owned(), "package.hidden".to_owned()],
        };
        Ok(Some(ReferredRecord::saying(may, None)))
    }

    fn listed(&self, _: &ModuleName) -> Vec<Listed> {
        vec![
            listed("package.install", "packages.package.install"),
            listed("package.update", "packages.package.update"),
        ]
    }

    fn invoke(
        &self,
        module: &ModuleName,
        command: &CommandId,
        record: &RecordId,
        _: Option<&RevisionToken>,
        _: &[(String, String)],
    ) -> Result<Written, Coded> {
        self.calls.borrow_mut().push((
            format!("invoke {module} {} {}", command.as_str(), record.as_str()),
            self.seat,
        ));
        Ok(Written::default())
    }
}

fn types() -> DeclaredTypes {
    let doc: toml::Table = "[[module]]\nname = \"packages\"\nkind = \"standard\"\n\
         [[type]]\nname = \"Package\"\nmodule = \"packages\"\n"
        .parse()
        .unwrap();
    DeclaredTypes::from_rows(
        doc.get("type"),
        &DeclaredModules::from_rows(doc.get("module")),
    )
}

fn package() -> TargetType {
    TargetType::parse("Package").unwrap()
}

fn record() -> RecordId {
    RecordId::parse("fs-tasks").unwrap()
}

#[test]
fn a_person_is_offered_only_what_the_door_says_and_the_module_lists() {
    let (types, door) = (types(), Door::on(Held::Person));
    let m = Mediator {
        types: &types,
        door: &door,
    };
    let got = m.actions(&package(), &record()).unwrap();
    // `package.install` is said and listed; `package.update` is listed but not said; `package.hidden` is said but never listed
    let ids: Vec<_> = got.offered().iter().map(|a| a.command().as_str()).collect();
    assert_eq!(ids, ["packages.package.install"]);
    assert_eq!(
        got.offered()[0].label().as_str(),
        "packages.package.install.label"
    );
    assert_eq!(got.module().as_str(), "packages");
}

#[test]
fn a_bot_seat_gets_nothing_and_nothing_is_ever_sent() {
    let (types, door) = (types(), Door::on(Held::Bot));
    let m = Mediator {
        types: &types,
        door: &door,
    };
    assert_eq!(
        m.actions(&package(), &record()).unwrap_err(),
        Refusal::NothingAllowed
    );
    assert_eq!(Refusal::NothingAllowed.code(), "ref-nothing-allowed");
    assert!(
        door.said().iter().all(|c| !c.starts_with("invoke")),
        "{:?}",
        door.said()
    );
}

#[test]
fn a_door_that_refuses_gives_its_own_reason_and_no_action() {
    let (types, mut door) = (types(), Door::on(Held::Person));
    door.refuses = true;
    let m = Mediator {
        types: &types,
        door: &door,
    };
    let no = m.actions(&package(), &record()).unwrap_err();
    assert_eq!(no.code(), "form-source-forbidden");
}

#[test]
fn a_record_the_module_does_not_hold_is_a_refusal_not_an_empty_offer() {
    let (types, mut door) = (types(), Door::on(Held::Person));
    door.record_known = false;
    let m = Mediator {
        types: &types,
        door: &door,
    };
    assert_eq!(
        m.actions(&package(), &record()).unwrap_err(),
        Refusal::NoRecord
    );
}

#[test]
fn an_undeclared_type_is_refused_and_no_door_is_touched() {
    let (types, door) = (types(), Door::on(Held::Person));
    let m = Mediator {
        types: &types,
        door: &door,
    };
    for name in ["Offer", "package", "Group"] {
        let of = TargetType::parse(name).unwrap();
        assert_eq!(
            m.actions(&of, &record()).unwrap_err(),
            Refusal::UndeclaredType,
            "{name}"
        );
    }
    assert_eq!(Refusal::UndeclaredType.code(), "ref-kind-unknown");
    assert!(
        door.said().is_empty(),
        "nothing was asked: {:?}",
        door.said()
    );
    // no description at all names no type either
    let none = DeclaredTypes::default();
    let m = Mediator {
        types: &none,
        door: &door,
    };
    assert_eq!(
        m.actions(&package(), &record()).unwrap_err(),
        Refusal::UndeclaredType
    );
}

#[test]
fn a_module_the_window_may_not_reach_is_never_asked() {
    let (types, mut door) = (types(), Door::on(Held::Person));
    door.reach = false;
    let m = Mediator {
        types: &types,
        door: &door,
    };
    assert_eq!(
        m.actions(&package(), &record()).unwrap_err(),
        Refusal::ModuleNotAdmitted
    );
    assert!(door.said().iter().all(|c| !c.starts_with("may")));
}

#[test]
fn the_chosen_command_goes_to_the_same_door_on_the_same_seat() {
    let (types, door) = (types(), Door::on(Held::Person));
    let m = Mediator {
        types: &types,
        door: &door,
    };
    let got = m.actions(&package(), &record()).unwrap();
    m.send(&got, &got.offered()[0].clone(), &[]).unwrap();
    assert!(
        door.calls.borrow().iter().all(|(_, s)| *s == Held::Person),
        "the seat is the one the door was made on, for every call"
    );
    assert_eq!(
        door.said().last().unwrap(),
        "invoke packages packages.package.install fs-tasks"
    );
}

#[test]
fn a_command_that_was_not_offered_is_not_sent() {
    let (types, door) = (types(), Door::on(Held::Person));
    let m = Mediator {
        types: &types,
        door: &door,
    };
    let got = m.actions(&package(), &record()).unwrap();
    // `update` is a command of the module, but the door did not say it may run here
    let forged = listed("package.update", "packages.package.update").action;
    let no = m.send(&got, &forged, &[]).unwrap_err();
    assert_eq!(no.code, "ref-action-not-offered");
    assert!(door.said().iter().all(|c| !c.starts_with("invoke")));
}

#[test]
fn the_real_door_refuses_an_undeclared_type_and_an_unknown_module() {
    use crate::registry::SystemPackaged;
    use crate::sources::{Limits, Modules, StarterSources};
    use std::path::Path;

    let none = tempfile::tempdir().unwrap();
    let modules = Modules::load(
        none.path(),
        Path::new("/nonexistent"),
        &SystemPackaged::new(),
    );
    let sources = StarterSources::new(modules, Limits::default());
    // no `[[type]]` row: refused before any module is looked up
    assert_eq!(
        ReferencedActions::actions(&sources, &package(), &record()).unwrap_err(),
        Refusal::UndeclaredType
    );
    // a declared type whose module is not installed: the door's own reason, never an offer
    let declared: DeclaredModules = [ModuleName::of_range("packages")].into_iter().collect();
    let sources = sources.declaring(declared).typed(types());
    let no = ReferencedActions::actions(&sources, &package(), &record()).unwrap_err();
    assert_eq!(no.code(), "host-notice-source-unknown");
}
