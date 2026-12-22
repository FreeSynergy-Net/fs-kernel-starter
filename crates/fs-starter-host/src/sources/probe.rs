//! What a probe (`--check-system`) may read. A list form is read without a scope; a module that serves it only in a scope of its own
//! (event: the calendars) says that word in its `commands.json` (`context` of a parameter, or a fixed `source.scope` of the form), and
//! the probe takes it from there, never from a word of the host ([`DeclaredScopes`]). A form of the kind `single-record` is read in the scope
//! of ONE record (a profile id, `urn:uuid:...`); a module refuses any other scope with 404 `unknown-scope` (the contract stays). So the
//! probe does not read it: it names it (`single-record-not-probed`, yellow), never red and never silent. Reading it with the id of
//! the first row of the list form is not done: the pairing of a list form and a single form of one type is the layout's business.
//!
//! Pattern: Specification – one predicate ("needs a record scope") splits the reads of a selection into those the probe makes and those it names; Query Object ([`DeclaredScopes`]) for the scopes a module declares.

use fs_forms_bind::FormRef;
use fs_forms_run::{Coded, DeclaredCommand};

use super::entries::{Selection, Wire};
use super::refusal::NotReady;

/// The form name (without version) whose scope is always one record id.
pub const SINGLE_RECORD: &str = "single-record";

/// The code of the yellow finding for a form the probe did not read.
pub const NOT_PROBED: &str = "single-record-not-probed";

/// The code of the yellow finding for a scoped form the module answered with `unknown-scope` (404) in the one read without a scope and
/// that no scope its `commands.json` declares answers: the module is alive, the form is declared, the probe has no scope to read it in.
pub const SKIPPED: &str = "check-skipped";

/// The code of the yellow finding for a form whose service answered `not-ready`: the module is up and holds nothing yet.
pub const EMPTY: &str = "module-empty";

/// What a probe did: one `read` line per form read, the forms it left out (`name@major.minor`), and the forms that were empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Probed {
    /// The lines of the reads, as `read_lines` makes them.
    pub read: Vec<String>,
    /// The forms of the module that need a record scope and were not read.
    pub not_probed: Vec<String>,
    /// The reads the service answered with `not-ready` (nothing read yet): empty, not a fault, said yellow (`empty_lines`).
    pub empty: Vec<Coded>,
    /// The scoped forms (`name@major.minor`) the module refused for want of a scope: the answer is the module's correct one, not a fault.
    pub scoped_skipped: Vec<String>,
}

impl Probed {
    /// The yellow findings (`single-record-not-probed module=M form=F`), one per form left out.
    #[must_use]
    pub fn not_probed_lines(&self, module: &str) -> Vec<String> {
        self.not_probed
            .iter()
            .map(|f| format!("{NOT_PROBED} module={module} form={f}"))
            .collect()
    }
}

impl Probed {
    /// The yellow findings `check-skipped scoped form module=M form=F`, one per scoped form the probe had no scope for (never red).
    #[must_use]
    pub fn skipped_lines(&self, module: &str) -> Vec<String> {
        self.scoped_skipped
            .iter()
            .map(|f| format!("{SKIPPED} scoped form module={module} form={f}"))
            .collect()
    }
}

impl Probed {
    /// The yellow findings for the reads that were empty: `module-empty module=M form=F source=N kind=K status=S reason="<the door's text>"`
    /// (what the refusal carried; a parameter it did not carry is left out).
    ///
    /// Pattern: Formatter (a refusal in, one stable line out; the decision "empty, not a fault" was made once, by `Wire::tolerates`).
    #[must_use]
    pub fn empty_lines(&self, module: &str) -> Vec<String> {
        self.empty
            .iter()
            .map(|c| {
                let said = |key: &str| c.params.iter().find(|(k, _)| k == key).map(|(_, v)| v);
                let mut words = vec![format!("{EMPTY} module={module}")];
                for key in ["form", "source", "kind", "status"] {
                    words.extend(said(key).map(|v| format!("{key}={v}")));
                }
                words.extend(said("reason").map(|v| format!("reason={v:?}")));
                words.join(" ")
            })
            .collect()
    }
}

/// The problems of a probe that are EMPTY reads: only those [`NotReady`] holds for. A problem of another kind that a read may
/// tolerate one day is never labelled `module-empty` (the one place that makes the choice, by the predicate and not by the way the
/// problem got here).
#[must_use]
pub(super) fn empty_of(problems: &[(u32, Coded)]) -> Vec<Coded> {
    problems
        .iter()
        .map(|(_, c)| c)
        .filter(|c| NotReady::is(c))
        .cloned()
        .collect()
}

/// The reads of `chosen` that need no scope, and the keys of the single-record forms left out.
#[must_use]
pub fn split(chosen: Selection) -> (Vec<Wire>, Vec<String>) {
    let (single, plain): (Vec<Wire>, Vec<Wire>) = chosen
        .wires
        .into_iter()
        .partition(|w| w.form.form.name == SINGLE_RECORD);
    (plain, keys(&single))
}

/// The keys (`name@major.minor`) of the forms of `wires`, each once.
#[must_use]
pub fn keys(wires: &[Wire]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in wires {
        let key = format!(
            "{}@{}.{}",
            w.form.form.name, w.form.form.major, w.form.form.minor
        );
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out
}

/// The scope words a module declares in its `commands.json`.
///
/// Pattern: Query Object – "in which scopes may this form be read?", answered from the declarations of the module alone.
#[derive(Debug)]
pub struct DeclaredScopes(pub Vec<DeclaredCommand>);

impl DeclaredScopes {
    /// The words to try for `form`: first the fixed scopes a parameter names for exactly this form (`source`), then the scopes the
    /// module fills parameters from (`context`: "the name of a scope that a source of the same module carries").
    #[must_use]
    pub fn candidates(&self, form: &FormRef) -> Vec<String> {
        let params = || self.0.iter().flat_map(|c| &c.params);
        let named = params()
            .filter_map(|p| p.source.as_ref())
            .filter(|s| {
                fs_kernel_interfaces::forms::parse_key(&s.form)
                    .is_some_and(|(name, v)| name == form.name && v.major == u64::from(form.major))
                    && s.vars().is_empty()
            })
            .map(|s| s.scope.as_str());
        let filled = params().filter_map(|p| p.context.as_deref());
        let mut out: Vec<String> = Vec::new();
        for word in named.chain(filled) {
            if !word.is_empty() && !out.iter().any(|w| w == word) {
                out.push(word.to_owned());
            }
        }
        out
    }

    /// `wires` with every read the module refuses for its scope moved to the first declared scope it answers; a read that no
    /// declared scope answers stays as it is, so its refusal is said.
    #[must_use]
    pub fn place(&self, wires: &[Wire], refused: impl Fn(&Wire) -> bool) -> Vec<Wire> {
        wires
            .iter()
            .map(|wire| {
                if !refused(wire) {
                    return wire.clone();
                }
                self.candidates(&wire.form.form)
                    .into_iter()
                    .map(|scope| Wire {
                        scope,
                        ..wire.clone()
                    })
                    .find(|moved| !refused(moved))
                    .unwrap_or_else(|| wire.clone())
            })
            .collect()
    }
}

#[cfg(test)]
mod empty_tests {
    use super::*;

    #[test]
    fn only_a_not_ready_problem_is_an_empty_read() {
        let not_ready = Coded::new("form-source-not-ready");
        let other = Coded::new("form-source-unknown-scope");
        let kept = empty_of(&[(0, other.clone()), (1, not_ready.clone()), (2, other)]);
        assert_eq!(kept, vec![not_ready]);
    }
}
