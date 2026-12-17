//! The way of a gesture to the module (SW-5): the port `Writer` of `fs-forms-run` on the service of one module. A gesture comes as ONE
//! call (contract key, record, arguments by field name, made by `args_of`); the host only turns the key into the id of its own name space
//! (the border of [`StarterSources::invoke`] stays the same), sends it, and after an accepted call reads the forms again.
//!
//! Pattern: Adapter - the port `fs_forms_run::Writer` on `FormSource.invoke` (args, problem, result).

use super::follow::Wires;
use super::lines::reload_problem;
use fs_forms_run::{Coded, FormData, FormRow, Invocation, SourceId, WireRow, Writer};

use std::sync::Arc;

use super::invoke;
use super::invoke_once;
use super::part::Part;
use super::session::Session;
use super::starter::StarterSources;

/// The connection of the window to one module: what a gesture writes and what the form shows afterwards.
#[derive(Debug)]
pub(super) struct ModuleWriter {
    sources: StarterSources,
    module: String,
    forms: Wires,
    /// The handle of the module: reads and writes go over it.
    part: Arc<Part>,
    /// The held connection of a window at level 2: a write goes as `invokeIf` over it and is part of the history.
    session: Option<Arc<Session>>,
}

impl ModuleWriter {
    pub(super) fn new(
        sources: StarterSources,
        module: &str,
        forms: Wires,
        part: Arc<Part>,
        session: Option<Arc<Session>>,
    ) -> Self {
        Self {
            sources,
            module: module.to_owned(),
            forms,
            part,
            session,
        }
    }
}

impl Writer for ModuleWriter {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        // the key of the contract (`card.move`) lives in the name space of the module: the id the host bound for it
        let id = format!("{}.{}", self.module, call.command);
        let record = call.record.as_deref().unwrap_or("");
        let key = self.sources.own_key(&self.module, &id)?;
        let written = match (&self.session, call.expect.as_ref()) {
            (Some(session), expect) => session.invoke_if(&key, record, &call.args, expect),
            // no held session (a service below level 2): a call with a precondition is still sent as `invokeIf`, never dropped, never
            // sent as the plain `invoke` that has no slot for it
            (None, Some(expect)) => invoke_once::call(
                &self.part,
                &self.module,
                &key,
                record,
                &call.args,
                expect,
                &self.sources.limits,
            ),
            (None, None) => invoke::call(
                &self.part,
                &self.module,
                &key,
                record,
                &call.args,
                &self.sources.limits,
            ),
        };
        self.sources.ended(&self.module, written).map(|_| ())
    }

    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        let read = self
            .sources
            .read_forms(&self.part, &self.module, &self.forms.snapshot())?;
        // a source that follows a choice whose record is gone reads nothing until the window chooses again (`rescope`)
        for (source, code) in &read.problems {
            eprintln!("{}", reload_problem(&self.module, *source, code));
        }
        self.forms.rest_gone(&read.problems);
        Ok(read.forms)
    }

    /// The new scope is read once on trial: a refusal of the module leaves the source as it was.
    fn open_scope(&self, source: SourceId, _form: &str, scope: &str) -> Result<(), Coded> {
        let n = source.number();
        let trial = self
            .forms
            .entering(n, scope)
            .ok_or_else(|| Coded::new("host-open-scope-unsupported"))?;
        let read = self.sources.read_forms(&self.part, &self.module, &trial)?;
        if let Some((_, code)) = read.problems.into_iter().find(|(s, _)| *s == n) {
            return Err(code);
        }
        self.forms.enter(n, scope);
        Ok(())
    }

    fn wire_page(&self, form: &str, scope: &str) -> Result<Option<Vec<WireRow>>, Coded> {
        self.sources
            .read_wire(&self.part, &self.module, form, scope)
            .map(Some)
    }

    fn page(&self, form: &str, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        self.sources
            .read_choices(&self.part, &self.module, form, scope)
            .map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::SystemPackaged;
    use crate::sources::{Limits, Modules};
    use fs_forms_run::SourceId;
    use std::path::Path;

    /// The module `groups` with the one command `task.create` (file `commands.json`, as the registry reads it).
    fn writer() -> (tempfile::TempDir, ModuleWriter) {
        let b = tempfile::tempdir().unwrap();
        let catalog = b.path().join("groups").join("catalog");
        std::fs::create_dir_all(&catalog).unwrap();
        std::fs::write(
            catalog.join("commands.json"),
            r#"{"module":"groups","version":"0.1.0","contract_version":"0.1.0","contract":"groups","scope":"own-contract","commands":[{"id":"groups.task.create","call":"x","capability":"task.create","access":"write","help":{"topic":"add","text":{"en":"e","de":"d"}}}]}"#,
        )
        .unwrap();
        let m = Modules::load(b.path(), Path::new("/nonexistent"), &SystemPackaged::new());
        let sources = StarterSources::new(m, Limits::default());
        let part = Arc::new(sources.part_later("groups"));
        let w = ModuleWriter::new(sources, "groups", Wires::default(), part, None);
        (b, w)
    }

    fn call(command: &str) -> Invocation {
        Invocation {
            source: SourceId::UNSAID,
            form: "tree".into(),
            command: command.into(),
            record: Some("r1".into()),
            args: vec![("name".into(), "x".into())],
            expect: None,
        }
    }

    #[test]
    fn a_key_of_the_command_set_is_bound_to_the_name_space_and_any_other_key_is_foreign() {
        let (_b, w) = writer();
        // `task.create` is `groups.task.create`: it passes the border (and then fails: this module has no program file)
        assert_eq!(
            w.invoke(&call("task.create")).unwrap_err().code,
            "host-notice-data-unreachable"
        );
        assert_eq!(
            w.invoke(&call("task.delete")).unwrap_err().code,
            "host-notice-invoke-foreign"
        );
        // a key that already carries the module is no alias: `groups.task.create` is `groups.groups.task.create`
        assert_eq!(
            w.invoke(&call("groups.task.create")).unwrap_err().code,
            "host-notice-invoke-foreign"
        );
    }

    #[test]
    fn the_forms_are_read_again_through_the_same_module_and_a_missing_module_is_unknown() {
        let (_b, w) = writer();
        // the module is known (its service is asked, and this one has no program file); another name is unknown
        let (_b2, mut other) = writer();
        other.module = "tasks".into();
        assert_eq!(
            other.reload().unwrap_err().code,
            "host-notice-source-unknown"
        );
        assert_eq!(w.reload().unwrap_err().code, "host-notice-data-unreachable");
    }

    #[test]
    fn a_precondition_is_never_dropped_by_a_connection_without_a_session() {
        let (_b, w) = writer();
        let mut with = call("task.create");
        with.expect = Some(fs_forms_run::RevisionToken::from_wire_text("3").expect("a wire token"));
        // it is SENT as `invokeIf` (and fails here only because this module has no program file), never sent as a plain `invoke`
        assert_eq!(
            w.invoke(&with).unwrap_err().code,
            "host-notice-data-unreachable"
        );
    }
}
