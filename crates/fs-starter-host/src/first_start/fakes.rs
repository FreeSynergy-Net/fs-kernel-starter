//! The fakes of the tests: a door whose `me` exists after a successful birth, a question with a script, waiting modules that count.
//!
//! Pattern: Fake objects (test doubles for the ports).

use std::cell::{Cell, RefCell};

use fs_components_words::Locale;
use fs_forms_run::Coded;

use super::ask::Ask;
use super::birth::{Birth, PersonName, Reply};
use super::door::{Anchor, Born, PersonDoor};
use super::waiting::{Started, Waiting};

/// A door over a state: `me` is there or not; a successful birth makes it there. Counts every call.
pub(super) struct FakeDoor {
    pub(super) me: Cell<bool>,
    pub(super) installed: bool,
    pub(super) refuse_birth: bool,
    pub(super) reads: Cell<u32>,
    pub(super) births: Cell<u32>,
    /// The arguments of the last birth the door was asked for.
    pub(super) last_args: RefCell<Vec<(String, String)>>,
}

impl FakeDoor {
    pub(super) fn empty() -> Self {
        Self {
            me: Cell::new(false),
            installed: true,
            refuse_birth: false,
            reads: Cell::new(0),
            births: Cell::new(0),
            last_args: RefCell::new(Vec::new()),
        }
    }
}

impl PersonDoor for FakeDoor {
    fn anchor(&self) -> Result<Anchor, Coded> {
        self.reads.set(self.reads.get() + 1);
        Ok(match (self.installed, self.me.get()) {
            (false, _) => Anchor::NoModule,
            (true, true) => Anchor::Present,
            (true, false) => Anchor::Missing,
        })
    }

    fn birth(&self, birth: &Birth) -> Result<Born, Coded> {
        self.births.set(self.births.get() + 1);
        *self.last_args.borrow_mut() = birth.args();
        if self.refuse_birth {
            return Err(Coded::new("form-source-forbidden"));
        }
        self.me.set(true);
        Ok(Born("urn:uuid:me".to_owned()))
    }
}

/// A question the person always answers yes to; counts how often it was asked.
#[derive(Default)]
pub(super) struct YesAsk(pub(super) Cell<u32>);

impl Ask for YesAsk {
    fn ask(&mut self, _: &Locale) -> Result<Birth, Coded> {
        self.0.set(self.0.get() + 1);
        match Reply::of("yes") {
            Some(Reply::Yes(consent)) => Ok(Birth::new(
                consent,
                PersonName::parse("Test Person").unwrap(),
            )),
            _ => unreachable!("yes is a yes"),
        }
    }
}

/// Waiting modules `a` and `b`; remembers that they were started.
#[derive(Default)]
pub(super) struct FakeWaiting(pub(super) RefCell<u32>);

impl Waiting for FakeWaiting {
    fn start(&self) -> Vec<Started> {
        *self.0.borrow_mut() += 1;
        ["catalog", "event"]
            .map(|m| Started {
                module: m.to_owned(),
                up: Ok(()),
            })
            .to_vec()
    }
}
