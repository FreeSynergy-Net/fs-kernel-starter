//! The subject `run`: a stored profile read as the [`Permit`] of a run.
//!
//! Pattern: Strategy in a Registry (`ProfileSubject`). Form of the record: values `command` (one per command key) and
//! `budget.<counter>` (a whole number); children with role `where` are conditions (kind, values = arguments, children with
//! role `part`). Everything else is refused: nothing in a permit is silently ignored.

use std::sync::Arc;

use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::{
    Budget, CommandKey, ConditionSpec, Keyed, Node, Permit, ProfileSubject, Reply,
};
use fs_types::contract_name::CheckedName;

use super::name::bad;
use super::shipped::ShippedProfiles;

const COMMAND: &str = "command";
const BUDGET: &str = "budget.";
const WHERE: &str = "where";
const PART: &str = "part";
/// Conditions inside conditions: more than any real profile, little enough for the stack.
const DEEPEST: u8 = 16;

/// The subject `run`; its shipped profiles (`sealed`, `session` of capture) come from the package that mounts it.
pub struct RunSubject {
    shipped: Arc<dyn ShippedProfiles>,
}

impl RunSubject {
    /// The key.
    pub const KEY: &'static str = "run";

    /// With the profiles `shipped` brings.
    #[must_use]
    pub fn new(shipped: Arc<dyn ShippedProfiles>) -> Self {
        Self { shipped }
    }

    /// The permit a stored or shipped profile means.
    ///
    /// # Errors
    /// `bad-arguments`: a field is unknown, twice or does not fit.
    pub(super) fn permit_of(profile: &Node) -> Result<Permit, Refusal> {
        let mut commands = Vec::new();
        let mut limits: Vec<(String, u64)> = Vec::new();
        for Value { path, text, .. } in &profile.values {
            if path == COMMAND {
                commands.push(command_key(text)?);
            } else if let Some(counter) = path.strip_prefix(BUDGET).filter(|c| word(c)) {
                let limit = text.parse().map_err(|_| bad("a limit is a whole number"))?;
                if limits.iter().any(|(c, _)| c == counter) {
                    return Err(bad("a limit is said once"));
                }
                limits.push((counter.to_owned(), limit));
            } else {
                return Err(bad("a run profile holds `command` and `budget.<counter>`"));
            }
        }
        let conditions = profile
            .children
            .iter()
            .map(|c| condition(c, WHERE, 0))
            .collect::<Result<Vec<_>, _>>()?;
        Permit::of(commands, conditions, Budget::of(limits))
    }
}

fn word(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A command key as the modules write them (the contract's [`CommandKey`], checked once here at the edge).
fn command_key(text: &str) -> Result<CommandKey, Refusal> {
    CommandKey::parse(text)
        .map_err(|_| bad("a command key is words of a-z, 0-9 and `-` joined by dots"))
}

fn condition(node: &Node, role: &str, depth: u8) -> Result<ConditionSpec, Refusal> {
    if node.role != role || node.kind.is_empty() || depth > DEEPEST {
        return Err(bad(
            "a condition has a kind, and hangs as `where` or `part`",
        ));
    }
    let mut spec = ConditionSpec::default();
    spec.kind.clone_from(&node.kind);
    spec.args.clone_from(&node.values);
    spec.parts = node
        .children
        .iter()
        .map(|c| condition(c, PART, depth + 1))
        .collect::<Result<_, _>>()?;
    if spec.is_bound() {
        return Err(bad("a stored condition never says what it is asked about"));
    }
    Ok(spec)
}

impl Keyed for RunSubject {
    fn key(&self) -> &str {
        Self::KEY
    }
}

impl ProfileSubject for RunSubject {
    fn check(&self, profile: &Node) -> Result<(), Refusal> {
        Self::permit_of(profile).map(|_| ())
    }

    fn shipped(&self) -> Reply<'_, Vec<Node>> {
        Box::pin(async { self.shipped.read() })
    }
}
