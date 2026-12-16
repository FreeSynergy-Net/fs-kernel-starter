//! The layer stack of one key as an object that owns its walk.
//!
//! Order (draft §4.3): a lock of the instance wins over every layer ("gesperrt schlägt jede Schicht"); else the highest
//! layer that holds a value that fits the declaration: active named profile (program part > general part; it inherits
//! what it lacks; Nachzug 17.11.) > program profile > general profile > system > instance default > block default. A
//! value that does not fit is a problem and the walk goes on downwards; a lock without a value that fits is the
//! problem `lock-refused` and holds nothing. A lock holds in EVERY profile. Values of the person under a lock stay
//! stored and count again after the unlock. The same for a program's value of a key that is changed globally only: it
//! stays stored, is skipped, and counts again once programs may change the key.
//!
//! Pattern: Value Object. Deviation: it carries behaviour (the walk), as "logic lives in the object" asks.

use fs_types::coded::Coded;

use crate::codes::{SettingCode, keys};
use crate::declare::Declaration;
use crate::layer::Layer;
use crate::program_rules::ProgramRules;
use crate::resolve::{Effective, Sources};
use crate::value::{Raw, Value};

/// Pattern: Value Object – what went wrong on the way, each with `key` and `layer`. Filled only by [`Stack`].
#[derive(Clone, Debug, Default)]
pub struct Problems(Vec<Coded<SettingCode>>);

impl Problems {
    /// Each problem, in the order met.
    pub fn iter(&self) -> impl Iterator<Item = &Coded<SettingCode>> {
        self.0.iter()
    }

    pub(crate) fn into_vec(self) -> Vec<Coded<SettingCode>> {
        self.0
    }

    /// Reads `raw` of `d` at `layer`; a value that does not fit is kept here.
    fn take(&mut self, d: &Declaration, layer: Layer, raw: Option<&Raw>) -> Option<Value> {
        match d.kind.read(&d.key, layer, raw?) {
            Ok(v) => Some(v),
            Err(p) => {
                self.0.push(p);
                None
            }
        }
    }
}

/// Pattern: Value Object that owns its walk – the layer stack of one key. A program value under global-only stays
/// stored and is skipped, like a lock.
pub struct Stack<'a> {
    sources: Sources<'a>,
    rules: &'a ProgramRules,
}

impl<'a> Stack<'a> {
    /// The stack over what was read (`sources`) under the person's `rules`.
    #[must_use]
    pub fn new(sources: Sources<'a>, rules: &'a ProgramRules) -> Self {
        Self { sources, rules }
    }

    /// The effective value of `d`, and the problems met on the way. A program value is skipped by the answer of
    /// [`ProgramRules::for_declaration`], the same one [`crate::ProgramMayOverride`] refuses by.
    #[must_use]
    pub fn effective(&self, d: &Declaration) -> (Effective, Problems) {
        let s = &self.sources;
        let mut problems = Problems::default();
        let instance = s.instance.values.values.get(&d.key);
        if let Some(lock) = s.instance.locks.get(&d.key) {
            let (value, from) = if let Some(v) = problems.take(d, Layer::Instance, instance) {
                (v, Layer::Instance)
            } else {
                // Locked without a value that fits (cannot happen through `Admin::lock`; a file edited by hand, a
                // choice removed by a new version of the block): the lock FAILS CLOSED. The block's default holds, the
                // lock stays visible (button and saving stay locked), and `lock-refused` says why. Nothing the person
                // set slips through (review N2).
                problems.0.push(
                    Coded::new(SettingCode::LockRefused).with_text(keys::KEY, d.key.as_str()),
                );
                (d.default.clone(), Layer::Default)
            };
            let lock = Some(lock.clone());
            return (Effective { value, from, lock }, problems);
        }
        let (named_person, named_program) = match s.named {
            Some((p, q)) => (p.values.get(&d.key), q.values.get(&d.key)),
            None => (None, None),
        };
        let program = s.program.values.get(&d.key);
        let (named_program, program) = if self.rules.for_declaration(d).lets_programs() {
            (named_program, program)
        } else {
            (None, None)
        };
        let walk: [(Layer, Option<&Raw>); 6] = [
            (Layer::NamedProgram, named_program),
            (Layer::NamedPerson, named_person),
            (Layer::Program, program),
            (Layer::Person, s.person.values.get(&d.key)),
            (Layer::System, s.system),
            (Layer::Instance, instance),
        ];
        let (value, from) = walk
            .into_iter()
            .find_map(|(layer, raw)| problems.take(d, layer, raw).map(|v| (v, layer)))
            .unwrap_or_else(|| (d.default.clone(), Layer::Default));
        let effective = Effective {
            value,
            from,
            lock: None,
        };
        (effective, problems)
    }
}
