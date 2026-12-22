//! One referred record as ONE read saw it: what the door allows (`may`), the revision that stands for what the person is shown, and
//! the values the host reads (`state`, `with`, `reason`). The object answers the questions; nobody else reads its values.
//!
//! Pattern: Value Object (Adapter of a row of `single-record` into what may be asked of it).

use std::collections::BTreeMap;

use fs_forms_run::{FormData, RevisionToken};
use fs_kernel_interfaces::module::RecordId;

/// The words of `state` with which the package is on the system (the module's contract of `single-record`).
const ON_SYSTEM: [&str; 3] = ["installed", "changed", "not-ours"];
/// The word of `state` with which it is not.
const ABSENT: &str = "absent";

/// Why what comes along cannot be shown, so nothing may be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unshowable {
    /// A name of the list is no record name.
    Unreadable,
    /// The read gave no revision: the press could not be held to what was shown.
    Unseen,
}

impl Unshowable {
    /// The host's text for it.
    #[must_use]
    pub(super) fn text_id(self) -> &'static str {
        match self {
            Self::Unreadable => "host-action-set-unreadable",
            Self::Unseen => "host-action-set-unseen",
        }
    }
}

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

    pub(super) fn value(&self, path: &str) -> Option<&str> {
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

    /// What comes along with a command on the record `id`: the module's list of names (`with`) without the record itself; nothing
    /// when the command `removes` (the list is what an install would bring). A list
    /// is shown only when the SAME read gave the revision it stands for; never a set the press could not be held to.
    ///
    /// # Errors
    /// [`Unshowable`]: a name cannot be read as a record, or names are listed and the read gave no revision.
    pub(super) fn along(&self, id: &RecordId, removes: bool) -> Result<Vec<RecordId>, Unshowable> {
        if removes {
            return Ok(Vec::new());
        }
        let listed = self.value("with").unwrap_or_default().split(',');
        let mut all = listed
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(|n| RecordId::parse(n).ok_or(Unshowable::Unreadable))
            .collect::<Result<Vec<_>, _>>()?;
        all.retain(|other| other != id);
        if !all.is_empty() && self.revision.is_none() {
            return Err(Unshowable::Unseen);
        }
        Ok(all)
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

    fn seen(mut r: ReferredRecord) -> ReferredRecord {
        r.revision = RevisionToken::from_wire_text("7");
        r
    }

    #[test]
    fn what_comes_along_leaves_the_record_itself_out() {
        let r = seen(ReferredRecord::saying(
            vec![],
            Some(&[("with", "fs-x, fs-a, fs-b")]),
        ));
        assert_eq!(
            r.along(&id("fs-x"), false).unwrap(),
            [id("fs-a"), id("fs-b")]
        );
        let alone = ReferredRecord::saying(vec![], None);
        assert_eq!(alone.along(&id("fs-x"), false).unwrap(), []);
    }

    #[test]
    fn a_list_without_a_revision_is_never_shown_as_the_set() {
        let r = ReferredRecord::saying(vec![], Some(&[("with", "fs-a")]));
        assert_eq!(r.along(&id("fs-x"), false), Err(Unshowable::Unseen));
        assert_eq!(r.along(&id("fs-x"), true), Ok(Vec::new()), "a removal");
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
