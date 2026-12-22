//! The revision each record of a page carries (`RecordView.revision` on the wire): an empty text says none, any other text is an opaque
//! `RevisionToken` the host never parses. It is the pin of a dialog and the `expect` of the write. The text is foreign data: it is taken
//! whole or refused (a cut token would be another revision), never cleaned.
//!
//! Pattern: Adapter (the wire text of a record in, the `RevisionToken` object out) - parse, don't validate: the check sits here, once.

use fs_forms_run::RevisionToken;
use fs_kernel_interfaces::formsource_capnp::record_view;

use super::answer::Limits;

/// The revision of one record: `Ok(None)` = the module says none (empty text).
///
/// # Errors
/// `()` when the text is not readable, longer than `limits.text` or holds a control character: the whole answer is refused.
fn revision_of(
    record: record_view::Reader<'_>,
    limits: &Limits,
) -> Result<Option<RevisionToken>, ()> {
    let wire = record
        .get_revision()
        .map_err(|_| ())?
        .to_str()
        .map_err(|_| ())?;
    if wire.is_empty() {
        return Ok(None);
    }
    if wire.len() > limits.text || wire.chars().any(char::is_control) {
        return Err(());
    }
    Ok(RevisionToken::from_wire_text(wire))
}

/// The revisions of a page by record key; a record without one is not listed (the shape of `FormData.revisions`).
///
/// # Errors
/// `()` as [`revision_of`], or an unreadable id.
pub(super) fn revisions(
    list: capnp::struct_list::Reader<'_, record_view::Owned>,
    limits: &Limits,
) -> Result<Vec<(String, RevisionToken)>, ()> {
    let mut out = Vec::new();
    for record in list {
        if let Some(token) = revision_of(record, limits)? {
            let key = record.get_id().map_err(|_| ())?.to_str().map_err(|_| ())?;
            out.push((key.to_owned(), token));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_kernel_interfaces::formsource_capnp::record_page;

    fn page(revisions: &[&str]) -> capnp::message::Builder<capnp::message::HeapAllocator> {
        let mut msg = capnp::message::Builder::new_default();
        let root = msg.init_root::<record_page::Builder>();
        let mut list = root.init_records(u32::try_from(revisions.len()).unwrap());
        for (i, rev) in (0..).zip(revisions) {
            let mut r = list.reborrow().get(i);
            r.set_id(format!("r{i}").as_str());
            r.set_revision(*rev);
        }
        msg
    }

    fn read(revs: &[&str], limits: &Limits) -> Result<Vec<(String, RevisionToken)>, ()> {
        let msg = page(revs);
        let reader = msg.get_root_as_reader::<record_page::Reader>().unwrap();
        revisions(reader.get_records().unwrap(), limits)
    }

    #[test]
    fn an_empty_revision_is_none_and_a_text_is_a_token_by_record_key() {
        let got = read(&["", "7", "abc"], &Limits::default()).unwrap();
        assert_eq!(
            got,
            vec![
                (
                    "r1".to_owned(),
                    RevisionToken::from_wire_text("7").expect("a wire token")
                ),
                (
                    "r2".to_owned(),
                    RevisionToken::from_wire_text("abc").expect("a wire token")
                ),
            ]
        );
        assert_eq!(read(&[""], &Limits::default()).unwrap().len(), 0);
    }

    #[test]
    fn a_token_over_the_border_or_with_a_control_character_refuses_the_answer() {
        let limits = Limits {
            text: 4,
            ..Limits::default()
        };
        assert!(read(&["12345"], &limits).is_err());
        assert!(read(&["1\n2"], &Limits::default()).is_err());
        assert_eq!(read(&["1234"], &limits).unwrap().len(), 1);
    }
}
