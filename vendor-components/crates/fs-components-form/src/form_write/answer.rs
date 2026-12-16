//! The answers of the host: what was done, or the refusal as a code with parameters.
//!
//! Pattern: Value Object – the result of a call, with the refusal codes as constants.

/// What a call made or changed (`result` of `FormSource.invoke`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WriteDone {
    /// The record the command made or changed; `None` for a delete.
    pub record: Option<String>,
    /// A short text for people the host gives back (a code, never a foreign sentence); `None` = nothing to say.
    pub text: Option<String>,
}

/// The code the host answers with when the data source wants a confirmation first and the window cannot ask it. The adapter
/// (not the host) turns it into the sentence `kanban.refused.ask-unsupported`.
pub const ASK_UNSUPPORTED: &str = "ask-unsupported";

/// The lock code of a field the module does not let change yet (no `change` channel): drawn as "not finished yet" in a tooltip, not as a
/// sentence. The word is also what [`NoWrite`](super::NoWrite) refuses with.
pub const UNSUPPORTED: &str = "unsupported";

/// The code of a gesture no `[[action]]` binds at this place (parameter `trigger`).
pub const GESTURE_UNBOUND: &str = "gesture-unbound";

/// The code of a gesture at the slot `menu` that names no entry where several actions hang (parameter `trigger`). The host passes
/// the code, the sentence is the adapter's (`kanban.refused.gesture-ambiguous`).
pub const GESTURE_AMBIGUOUS: &str = "gesture-ambiguous";

/// A refusal: a code (the tail of a translation key) and its parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteRefused {
    /// The code.
    pub code: String,
    /// The parameters, in order.
    pub params: Vec<(String, String)>,
}

impl WriteRefused {
    /// A refusal with a code and no parameters.
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_owned(),
            params: Vec::new(),
        }
    }

    /// A refusal that belongs to one field of the question: `code` with the parameter `field` (the name the host gave the field). The
    /// dialog stays open and says the reason at that field.
    pub fn at_field(code: &str, field: &str) -> Self {
        Self {
            code: code.to_owned(),
            params: vec![("field".to_owned(), field.to_owned())],
        }
    }

    /// `gesture-ambiguous` with the parameter `trigger`.
    pub fn ambiguous(trigger: &str) -> Self {
        Self {
            code: GESTURE_AMBIGUOUS.to_owned(),
            params: vec![("trigger".to_owned(), trigger.to_owned())],
        }
    }

    /// `gesture-unbound` with the parameter `trigger`.
    pub fn unbound(trigger: &str) -> Self {
        Self {
            code: GESTURE_UNBOUND.to_owned(),
            params: vec![("trigger".to_owned(), trigger.to_owned())],
        }
    }
}
