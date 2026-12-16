//! One referred record as ONE read saw it: what the door allows (`may`), the revision that stands for what the person is shown, and
//! the values the host reads (`state`, `with`, `reason`). The object answers the questions; nobody else reads its values.
//!
//! Pattern: Value Object (Adapter of a row of `single-record` into what may be asked of it).

use std::collections::BTreeMap;

use fs_forms_run::{FormData, RevisionToken};
use fs_interfaces::module::RecordId;

/// The words of `state` with which the package is on the system (the module's contract of `single-record`).
const ON_SYSTEM: [&str; 3] = ["installed", "changed", "not-ours"];
/// The word of `state` with which it is not.
const ABSENT: &str = "absent";

/// A record of another module, as the read that gave its actions saw it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReferredRecord {
    may: Vec<String>,
    revision: Option<RevisionToken>,
    values: BTreeMap<String, String>,
}

impl ReferredRecord {
    /// The record `id` of `data`, or `None` when the page does not hold it.
    #[must_use]
    pub(super) fn of(data: &FormData, id: &RecordId) -> Option<Self> {
        let row = data.rows.iter().find(|r| r.key == id.as_str())?;
        Some(Self {
            may: row.may.clone(),
            revision: data
                .revisions
                .iter()
                .find(|(key, _)| key == id.as_str())
                .map(|(_, r)| r.clone()),
            values: row
                .values
                .iter()
                .flat_map(|(_, all)| all)
                .map(|v| (v.path.clone(), v.text.clone()))
                .collect(),
        })
    }

    /// The keys the door allows.
    #[must_use]
    pub(super) fn may(&self) -> &[String] {
        &self.may
    }

    /// The precondition of a command on this record; `None`: the module asks none.
    #[must_use]
    pub(super) fn revision(&self) -> Option<&RevisionToken> {
        self.revision.as_ref()
    }

    fn value(&self, path: &str) -> Option<&str> {
        self.values
            .get(path)
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    }

    /// The name of the record.
    #[must_use]
    pub(super) fn label(&self) -> Option<&str> {
        self.value("label")
    }

    /// The package is on the system.
    #[must_use]
    pub(super) fn on_system(&self) -> bool {
        self.value("state").is_some_and(|s| ON_SYSTEM.contains(&s))
    }

    /// Why the module offers no install of an absent package: its own sentence.
    #[must_use]
    pub(super) fn blocked(&self) -> Option<&str> {
        self.value("reason")
            .filter(|_| self.value("state") == Some(ABSENT))
    }

    /// Everything a person reads before the yes: the record itself and what comes along (`with`, the module's list of names).
    /// `None`: a name cannot be read as a record, so the set cannot be shown.
    #[must_use]
    pub(super) fn set(&self, id: &RecordId) -> Option<Vec<RecordId>> {
        let along = self.value("with").unwrap_or_default().split(',');
        std::iter::once(Some(id.clone()))
            .chain(
                along
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .map(RecordId::parse),
            )
            .collect()
    }

    /// A record a test says: the door's `may` and the values.
    #[cfg(test)]
    pub(super) fn saying(may: Vec<String>, values: Option<&[(&str, &str)]>) -> Self {
        Self {
            may,
            revision: None,
            values: values
                .unwrap_or_default()
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> RecordId {
        RecordId::parse(s).unwrap()
    }

    #[test]
    fn the_set_shown_holds_the_record_and_everything_along() {
        let r = ReferredRecord::saying(vec![], Some(&[("with", "fs-a, fs-b")]));
        assert_eq!(
            r.set(&id("fs-x")).unwrap(),
            [id("fs-x"), id("fs-a"), id("fs-b")]
        );
        let alone = ReferredRecord::saying(vec![], None);
        assert_eq!(alone.set(&id("fs-x")).unwrap(), [id("fs-x")]);
    }

    #[test]
    fn state_and_reason_answer_the_two_questions() {
        let installed = ReferredRecord::saying(vec![], Some(&[("state", "installed")]));
        assert!(installed.on_system() && installed.blocked().is_none());
        let stuck = ReferredRecord::saying(vec![], Some(&[("state", "absent"), ("reason", "why")]));
        assert_eq!(stuck.blocked(), Some("why"));
        assert!(!stuck.on_system());
        let unknown = ReferredRecord::saying(vec![], Some(&[("state", "not-confirmed")]));
        assert!(!unknown.on_system());
    }
}
