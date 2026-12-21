//! The `Door` port: a call of an AI actor goes over a seat link to the module's door, which checks again (rights, rules, human-only, profile).
//! This adapter adds no right. It turns the answer's fields into [`Field`]s and marks every field the module declared `secret` with
//! [`Field::secret`], so the gate drops it. The link itself is the port [`SeatLink`].
//!
//! The production link is [`NoSeatLink`] (fail closed: every call is refused `no-seat`) until the contract can seat an AI actor (see the report of
//! order M1b: there is no `Actor::Ai` in `fs-kernel-interfaces` and `Attested` has no AI kind; `invokeIf` is record-bound and answers a write result, not fields).
//!
//! Pattern: Adapter + Facade (the door of the module stays the wall), Null Object for the missing link.

use std::sync::Arc;

use fs_connection_mcp::{
    AiActor, Arguments, CommandKey, Door, Field, FieldName, Outcome, Refusal, RefusalCode,
};
use serde_json::Value;

use super::secrets::SecretNames;

/// One field of the module's answer, as the link read it from the wire.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkAnswer {
    /// `(name, value)` pairs; a name that is not a well-formed field name is dropped by the door adapter.
    pub fields: Vec<(String, Value)>,
}

/// The module's door refused, with its code (the door owns its codes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkFault(pub &'static str);

/// Pattern: Port – the seat link of one actor to the module that declared `command` (`connect_seat` plus the form-source call).
pub trait SeatLink: Send + Sync {
    /// Calls `command` for `actor`; the door behind the link checks the seat again.
    ///
    /// # Errors
    /// The door's refusal code.
    fn call(
        &self,
        actor: &AiActor,
        command: &CommandKey,
        arguments: &Arguments,
    ) -> Result<LinkAnswer, LinkFault>;
}

/// No seat can be made: every call is refused (the standard until the contract can seat an AI actor).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSeatLink;

impl SeatLink for NoSeatLink {
    fn call(&self, _: &AiActor, _: &CommandKey, _: &Arguments) -> Result<LinkAnswer, LinkFault> {
        Err(LinkFault("no-seat"))
    }
}

/// The door of the bridge over a [`SeatLink`].
pub struct SeatDoor {
    link: Arc<dyn SeatLink>,
    secrets: SecretNames,
}

impl SeatDoor {
    /// A door over `link`; `secrets` is the set the catalog filled.
    #[must_use]
    pub fn new(link: Arc<dyn SeatLink>, secrets: SecretNames) -> Self {
        Self { link, secrets }
    }
}

impl Door for SeatDoor {
    fn call(
        &self,
        actor: &AiActor,
        command: &CommandKey,
        arguments: &Arguments,
    ) -> Result<Outcome, Refusal> {
        let answer = self
            .link
            .call(actor, command, arguments)
            .map_err(|f| Refusal::new(RefusalCode::from_door(f.0)))?;
        let fields = answer
            .fields
            .into_iter()
            .filter_map(|(name, value)| {
                let name = FieldName::parse(&name).ok()?;
                Some(if self.secrets.is_secret(command, &name) {
                    Field::secret(name, value)
                } else {
                    Field::plain(name, value)
                })
            })
            .collect();
        Ok(Outcome::new(fields))
    }
}
