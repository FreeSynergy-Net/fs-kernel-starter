//! The reasons of the write rules: their codes, their problem kinds and the one type they travel in.
//!
//! Pattern: Adapter ([`SettingWhy`]) + Value Object (codes and kinds as data).

use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};
use fs_kernel_registry::Keyed;
use fs_types::coded::Coded;

use crate::codes::{SettingCode, keys};
use crate::names::SettingKey;

/// The codes and their list in one place, so a code cannot be added without being listed.
macro_rules! reason_codes {
    ($($name:ident = $word:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $word, "`")]
            pub const $name: ReasonCode = ReasonCode::fixed($word);
        )+
        /// Every reason code of the write rules of this crate.
        pub const REASON_CODES: &[ReasonCode] = &[$($name),+];
    };
}

reason_codes!(
    LOCKED = "settings.locked",
    GLOBAL_ONLY = "settings.global-only",
    NO_RIGHT = "settings.no-right",
    SHIPPED = "settings.shipped",
    DOES_NOT_FIT = "settings.does-not-fit",
    RULES_NOT_KNOWN = "settings.rules-not-known",
);

/// Pattern: Value Object – a problem kind of fs-settings as data: its key and its status.
pub(crate) struct SettingProblem {
    key: &'static str,
    status: Status,
}

impl Keyed for SettingProblem {
    fn key(&self) -> &str {
        self.key
    }
}

impl ProblemKind for SettingProblem {
    fn status(&self) -> Status {
        self.status
    }
}

/// 403: `Locked`, `GlobalOnly` (both its codes), `NoRight`, `Shipped`.
pub(crate) static FORBIDDEN: SettingProblem = SettingProblem {
    key: "forbidden",
    status: Status::fixed(403),
};
/// 422: `DoesNotFit`.
pub(crate) static INVALID: SettingProblem = SettingProblem {
    key: "invalid",
    status: Status::fixed(422),
};

/// Pattern: Adapter – the reason of any write rule behind one type, so rules with different reasons can be chained
/// and a new rule needs no change here.
#[derive(Debug)]
pub struct SettingWhy {
    reason: Box<dyn Why>,
    /// What the old save paths answer; `None` for a reason this crate does not know.
    refusal: Option<Coded<SettingCode>>,
}

/// Pattern: Adapter – a reason of this crate also as the code of the old save paths.
pub(crate) trait Refusing: Why {
    /// The refusal of a write of `key`.
    fn refusal(&self, key: &SettingKey) -> Coded<SettingCode>;
}

impl SettingWhy {
    /// `reason` behind the one type.
    #[must_use]
    pub fn new<N: Why + 'static>(reason: N) -> Self {
        Self {
            reason: Box::new(reason),
            refusal: None,
        }
    }

    /// `reason` about `key`, keeping its code for the old save paths.
    pub(crate) fn about<N: Refusing + 'static>(reason: N, key: &SettingKey) -> Self {
        Self {
            refusal: Some(reason.refusal(key)),
            reason: Box::new(reason),
        }
    }

    /// The code of the old save paths; `no-right` when the reason has none (fail closed).
    pub(crate) fn refusal(&self, key: &SettingKey) -> Coded<SettingCode> {
        self.refusal.clone().unwrap_or_else(|| NoRight.refusal(key))
    }

    /// The reason itself.
    #[must_use]
    pub fn why(&self) -> &dyn Why {
        self.reason.as_ref()
    }
}

impl Why for SettingWhy {
    fn kind(&self) -> &'static dyn ProblemKind {
        self.reason.kind()
    }

    fn code(&self) -> ReasonCode {
        self.reason.code()
    }
}

/// Pattern: Value Object – the reason: this view may not write (a bot, a run, a claimed actor).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoRight;

impl Why for NoRight {
    fn kind(&self) -> &'static dyn ProblemKind {
        &FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        NO_RIGHT
    }
}

impl Refusing for NoRight {
    fn refusal(&self, key: &SettingKey) -> Coded<SettingCode> {
        Coded::new(SettingCode::NoRight).with_text(keys::KEY, key.as_str())
    }
}
