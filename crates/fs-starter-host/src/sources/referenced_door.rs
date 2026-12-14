//! The real door of the mediator: the host's own connection to a module (`StarterSources`), as the person who started it.
//!
//! Pattern: Adapter (the port `RecordDoor` and the trait `ReferencedActions` on `StarterSources`).

use fs_components_commands::CommandId;
use fs_forms_run::Coded;
use fs_interfaces::module::{RecordId, TargetType};

use super::admission::ModuleName;
use super::choices::job;
use super::declared;
use super::entries::Wire;
use super::invoke::Written;
use super::probe::SINGLE_RECORD;
use super::referenced::{
    Action, Actions, Listed, Mediator, RecordDoor, ReferencedActions, Refusal,
};
use super::starter::StarterSources;

impl RecordDoor for StarterSources {
    fn reaches(&self, module: &ModuleName) -> bool {
        // the one border of the window (`admission.rs`, and the settings module's own border): the same answer a source gets
        self.admits(module, module).is_some()
    }

    fn may(
        &self,
        module: &ModuleName,
        of: &TargetType,
        record: &RecordId,
    ) -> Result<Option<Vec<String>>, Coded> {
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
        let rows = part.read(
            job(module.as_str().to_owned(), wire, self.limits),
            "page",
            self.limits.time,
        )?;
        Ok(rows
            .into_iter()
            .find(|row| row.key == record.as_str())
            .map(|row| row.may))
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
        args: &[(String, String)],
    ) -> Result<Written, Coded> {
        // the one road of a command to a module: own name space only, the handle of the person's own connection
        StarterSources::invoke(
            self,
            module.as_str(),
            command.as_str(),
            record.as_str(),
            args,
        )
    }
}

impl ReferencedActions for StarterSources {
    fn actions(&self, of: &TargetType, record: &RecordId) -> Result<Actions, Refusal> {
        Mediator {
            types: &self.types,
            door: self,
        }
        .actions(of, record)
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
