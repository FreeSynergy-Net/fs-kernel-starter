//! The real door of the mediator: the host's own connection to a module (`StarterSources`), as the person who started it.
//!
//! Pattern: Adapter (the port `RecordDoor` and the trait `ReferencedActions` on `StarterSources`).

use fs_components_commands::CommandId;
use fs_forms_run::{Coded, FormData, RevisionToken};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::module::{RecordId, TargetType};
use fs_rpc::Job;

use super::admission::ModuleName;
use super::answer::Limits;
use super::declared;
use super::entries::Wire;
use super::invoke::Written;
use super::invoke_once;
use super::pages::read_pages;
use super::probe::SINGLE_RECORD;
use super::referenced::{
    Action, Actions, Listed, Mediator, RecordDoor, ReferencedActions, Refusal,
};
use super::referred_record::ReferredRecord;
use super::starter::StarterSources;

impl RecordDoor for StarterSources {
    fn reaches(&self, module: &ModuleName) -> bool {
        // the one border of the window (`admission.rs`, and the settings module's own border): the same answer a source gets
        self.admits(module, module).is_some()
    }

    fn read(
        &self,
        module: &ModuleName,
        of: &TargetType,
        record: &RecordId,
    ) -> Result<Option<ReferredRecord>, Coded> {
        let known = self.modules.find(module.as_str()).ok_or_else(|| {
            Coded::new("host-notice-source-unknown").with("contract", module.as_str())
        })?;
        let entries = declared::entries_in(known.catalog().as_ref()).map_err(|why| {
            Coded::new("host-notice-data-contract")
                .with("contract", module.as_str())
                .with("cause", why)
        })?;
        // the form of ONE record of this type, as the module declares it; its scope is the id of the record
        let Some(entry) = entries
            .iter()
            .find(|e| e.data_type == of.as_str() && e.form.form.name == SINGLE_RECORD)
        else {
            return Ok(None);
        };
        let wire = Wire {
            source: 0,
            form: entry.form.clone(),
            data_type: of.as_str().to_owned(),
            scope: record.as_str().to_owned(),
            follows: false,
        };
        let part = self.part_later(module.as_str());
        let forms = part.read(
            forms_job(module.as_str().to_owned(), wire, self.limits),
            "page",
            self.limits.time,
        )?;
        Ok(forms
            .iter()
            .find_map(|data| ReferredRecord::of(data, record)))
    }

    fn listed(&self, module: &ModuleName) -> Vec<Listed> {
        self.modules
            .commands(module.as_str())
            .filter_map(|e| {
                Some(Listed {
                    key: e.key.clone()?,
                    action: Action {
                        command: e.command.id.clone(),
                        label: e.command.label.clone(),
                        access: e.access,
                    },
                })
            })
            .collect()
    }

    fn invoke(
        &self,
        module: &ModuleName,
        command: &CommandId,
        record: &RecordId,
        expect: Option<&RevisionToken>,
        args: &[(String, String)],
    ) -> Result<Written, Coded> {
        // the one road of a command to a module: own name space only, the handle of the person's own connection
        let (module, record) = (module.as_str(), record.as_str());
        let Some(expect) = expect else {
            return StarterSources::invoke(self, module, command.as_str(), record, args);
        };
        // the precondition of the read that showed the set: `invokeIf`, never a plain call without it
        let key = self.own_key(module, command.as_str())?;
        let part = self.part_later(module);
        let sent = invoke_once::call(&part, module, &key, record, args, expect, &self.limits);
        self.ended(module, sent)
    }
}

impl ReferencedActions for StarterSources {
    fn look(&self, of: &TargetType, record: &RecordId) -> Result<Actions, Refusal> {
        Mediator {
            types: &self.types,
            door: self,
        }
        .look(of, record)
    }

    fn send(
        &self,
        from: &Actions,
        chosen: &Action,
        args: &[(String, String)],
    ) -> Result<Written, Coded> {
        Mediator {
            types: &self.types,
            door: self,
        }
        .send(from, chosen, args)
    }
}

/// The forms of one read of `wire` (the rows with their revisions).
pub(super) fn forms_job(
    module: String,
    wire: Wire,
    limits: Limits,
) -> Job<Result<Vec<FormData>, Coded>> {
    Box::new(move |client| {
        Box::pin(async move {
            let client: form_source::Client = capnp::capability::FromClientHook::new(client.hook);
            Ok(read_pages(&client, &module, &[wire], &limits)
                .await
                .map(|read| read.forms))
        })
    })
}
