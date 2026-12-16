//! Fixtures of the profile store tests.
//!
//! Pattern: Fake (a shipped source that can be switched off) + Object Mother (contexts and nodes).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use fs_interfaces::module::{Actor, Caller, Context, Refusal, Value};
use fs_interfaces::object::{Node, ProfileRef, ProfileSubject, Registry};
use fs_settings::{Catalog, Declares};
use fs_settings::{
    LockProfiles, MemoryRecords, NoShipped, PROFILE_KIND, ProfileRecords, ProfileStore, RunSubject,
    SettingsSubject, ShellSettings, ShippedProfiles,
};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference};

pub struct Source {
    pub nodes: Mutex<Vec<Node>>,
    pub broken: AtomicBool,
}

impl ShippedProfiles for Source {
    fn read(&self) -> Result<Vec<Node>, Refusal> {
        if self.broken.load(Ordering::SeqCst) {
            return Err(Refusal::from_wire("unavailable", 503, "gone", None));
        }
        Ok(self.nodes.lock().unwrap().clone())
    }
}

pub struct Anyone;

impl LockProfiles for Anyone {
    fn may_lock(&self, _who: &Context) -> bool {
        true
    }
}

pub struct World {
    pub store: ProfileStore,
    pub records: Arc<MemoryRecords>,
    pub source: Arc<Source>,
}

pub fn catalog() -> Catalog {
    let styles = vec!["calm".to_owned()];
    let fronts = vec!["standard".to_owned()];
    let shell = ShellSettings::new(styles, "calm".into(), fronts, "standard".into());
    Catalog::of(shell.declarations().unwrap()).unwrap()
}

pub fn world(shipped: Vec<Node>) -> World {
    let source = Arc::new(Source {
        nodes: Mutex::new(shipped),
        broken: AtomicBool::new(false),
    });
    let records = Arc::new(MemoryRecords::default());
    let mut subjects: Registry<dyn ProfileSubject> = Registry::default();
    assert!(
        subjects
            .register(Box::new(RunSubject::new(source.clone())))
            .is_ok()
    );
    assert!(
        subjects
            .register(Box::new(SettingsSubject::new(
                catalog(),
                Arc::new(NoShipped)
            )))
            .is_ok()
    );
    let store = ProfileStore::new(subjects, records.clone()).with_locks(Arc::new(Anyone));
    World {
        store,
        records,
        source,
    }
}

pub fn run(name: &str, commands: &[&str]) -> Node {
    let mut node = Node::new(PROFILE_KIND, name);
    node.values = commands.iter().map(|c| Value::new("command", c)).collect();
    node.values.push(Value::new("budget.steps", "3"));
    node
}

pub fn stored(w: &World) -> Vec<Node> {
    w.records.list("run").unwrap()
}

fn context(actor: Actor) -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let person = PersonRef {
        id: Reference::parse("https://example.org/ada").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    };
    Context::from_connection(caller, actor, person)
}

pub fn person() -> Context {
    context(Actor::Person)
}

pub fn bot() -> Context {
    context(Actor::Bot)
}

/// Person · run of a person · run of a bot · bot: only the first writes.
pub fn strangers(profile: &str) -> [(&'static str, Context); 3] {
    let run = ProfileRef::named(profile).unwrap();
    [
        ("run of a person", person().in_run(run.clone())),
        ("run of a bot", bot().in_run(run)),
        ("bot", bot()),
    ]
}
