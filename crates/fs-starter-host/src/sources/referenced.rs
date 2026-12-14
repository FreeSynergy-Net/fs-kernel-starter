//! What a person may do with a record that a field of ANOTHER module refers to (`ref:` field, `FieldDescription::target`): the host
//! resolves the type to the module that owns it (the `[[type]]` rows of the program description), asks that module's door which commands
//! may run on that record, and sends the chosen command to the same door. The two modules never talk to each other.
//!
//! Pattern: Mediator – the host joins the module that shows a reference with the module that owns the referred type, over the one
//! command path; neither knows the other.
//!
//! SECURITY: there is no seat, person or identity in any signature here. Both calls go over the connection this host holds as the
//! person who started it (the seat of `part_later`, made by the link plan of the program); nothing a field, a module or a caller says can
//! pick another one or raise it. What is offered is only what the owning module's door answers in `may` for this record on that seat
//! (the door decides; a bot seat is answered nothing by it), narrowed to commands the module lists in its own command set. The host adds
//! nothing, and a chosen command is sent only when it is one of the offered ones.

use fs_components_commands::{CommandId, TextKey};
use fs_forms_run::Coded;
use fs_interfaces::module::{RecordId, TargetType};

use super::admission::ModuleName;
use super::choices::job;
use super::declared;
use super::declared_types::DeclaredTypes;
use super::entries::Wire;
use super::invoke::Written;
use super::probe::SINGLE_RECORD;
use super::starter::StarterSources;

/// The command of a module, as the module names it: its id in the host's command registry and the key of its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    command: CommandId,
    label: TextKey,
}

impl Action {
    /// The command, in the name space of the owning module.
    #[must_use]
    pub fn command(&self) -> &CommandId {
        &self.command
    }

    /// The key of the words of this command (the module's own text; the caller draws it).
    #[must_use]
    pub fn label(&self) -> &TextKey {
        &self.label
    }
}

/// What the owning module's door lets the person do with one record, in the module's own words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actions {
    module: ModuleName,
    record: RecordId,
    offered: Vec<Action>,
}

impl Actions {
    /// The module that answered.
    #[must_use]
    pub fn module(&self) -> &ModuleName {
        &self.module
    }

    /// The commands, in the order the module's command set lists them. Never empty (an empty answer is a [`Refusal`]).
    #[must_use]
    pub fn offered(&self) -> &[Action] {
        &self.offered
    }
}

/// Why no action is offered. The words (`code`) are drawn as the disabled state ("not possible - <reason>").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The type is not named by the program description (or named twice with two modules, or for a module it does not declare):
    /// nothing is asked.
    UndeclaredType,
    /// The program may not reach the owning module (the border of the window says no).
    ModuleNotAdmitted,
    /// The owning module serves no single record of this type, or its answer holds no such record.
    NoRecord,
    /// The door answered, and no command of the module's set may run on this record for this seat.
    NothingAllowed,
    /// The door refused the read or could not be reached; the code says which.
    Door(Coded),
}

impl Refusal {
    /// The code a page shows (`ref-kind-unknown` is the word of the forms contract for an unknown type).
    #[must_use]
    pub fn code(&self) -> String {
        match self {
            Self::UndeclaredType => "ref-kind-unknown".to_owned(),
            Self::ModuleNotAdmitted => "ref-module-not-admitted".to_owned(),
            Self::NoRecord => "ref-record-unserved".to_owned(),
            Self::NothingAllowed => "ref-nothing-allowed".to_owned(),
            Self::Door(c) => c.code.clone(),
        }
    }
}

/// Pattern: Mediator – the commands of the module that owns the type a field refers to, for one record, on the person's own seat.
pub trait ReferencedActions {
    /// What the person may do with `record` of the type `of`.
    ///
    /// # Errors
    /// A [`Refusal`]: no action is offered, and the reason.
    fn actions(&self, of: &TargetType, record: &RecordId) -> Result<Actions, Refusal>;

    /// Send `chosen` (one of `from.offered()`) for the record `from` was asked about, on the same seat, with `args` (by the field
    /// names of the module).
    ///
    /// # Errors
    /// `ref-action-not-offered` (the command is not one `from` offered: nothing is sent), else the refusal of the door as its code.
    fn send(
        &self,
        from: &Actions,
        chosen: &Action,
        args: &[(String, String)],
    ) -> Result<Written, Coded>;
}

/// One command a module lists: the key of the contract (what the door's `may` says), the id, the words.
#[derive(Clone, Debug)]
pub(super) struct Listed {
    pub key: String,
    pub action: Action,
}

/// Pattern: Port – the door of a module on the person's own seat: the one thing the mediator needs. The host's real way is
/// [`StarterSources`]; a test brings a made-up door.
pub(super) trait RecordDoor {
    /// Whether this program may reach `module` at all.
    fn reaches(&self, module: &ModuleName) -> bool;
    /// The keys `may` of the single record `record` of the type `of`; `None`: the module serves no single record of this type, or its
    /// answer holds no such record.
    ///
    /// # Errors
    /// The refusal of the door or the code of the connection.
    fn may(
        &self,
        module: &ModuleName,
        of: &TargetType,
        record: &RecordId,
    ) -> Result<Option<Vec<String>>, Coded>;
    /// The commands of the module's own set.
    fn listed(&self, module: &ModuleName) -> Vec<Listed>;
    /// Run `command` of `module` on `record`.
    ///
    /// # Errors
    /// As [`StarterSources::invoke`].
    fn invoke(
        &self,
        module: &ModuleName,
        command: &CommandId,
        record: &RecordId,
        args: &[(String, String)],
    ) -> Result<Written, Coded>;
}

/// The mediator over a door; the types come from the program description. It holds no seat: the door IS the seat.
pub(super) struct Mediator<'a, D: RecordDoor + ?Sized> {
    pub types: &'a DeclaredTypes,
    pub door: &'a D,
}

impl<D: RecordDoor + ?Sized> ReferencedActions for Mediator<'_, D> {
    fn actions(&self, of: &TargetType, record: &RecordId) -> Result<Actions, Refusal> {
        let module = self.types.module_of(of).ok_or(Refusal::UndeclaredType)?;
        if !self.door.reaches(module) {
            return Err(Refusal::ModuleNotAdmitted);
        }
        let may = self
            .door
            .may(module, of, record)
            .map_err(Refusal::Door)?
            .ok_or(Refusal::NoRecord)?;
        // only what the door said AND the module lists in its own set; a key the module never listed is dropped (never sent), and the
        // order is the module's
        let offered: Vec<Action> = self
            .door
            .listed(module)
            .into_iter()
            .filter(|l| may.contains(&l.key))
            .map(|l| l.action)
            .collect();
        if offered.is_empty() {
            return Err(Refusal::NothingAllowed);
        }
        Ok(Actions {
            module: module.clone(),
            record: record.clone(),
            offered,
        })
    }

    fn send(
        &self,
        from: &Actions,
        chosen: &Action,
        args: &[(String, String)],
    ) -> Result<Written, Coded> {
        if !from.offered.contains(chosen) {
            return Err(Coded::new("ref-action-not-offered")
                .with("module", from.module.as_str())
                .with("command", chosen.command.as_str()));
        }
        self.door
            .invoke(&from.module, &chosen.command, &from.record, args)
    }
}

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

#[cfg(test)]
#[path = "referenced_tests.rs"]
mod tests;
