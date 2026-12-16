//! The view state handed from one component to another.
//!
//! Pattern: Memento – what is kept is typed values under keys; the keeper reads nothing else of the component.

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use std::fmt::Write as _;

use fs_types::BasicType;
use fs_types::value_kind::{BasicKind, Canonical, ValueKind, Written};

use super::{ItemKey, word_name};

word_name!(
    /// What one entry of a [`ViewState`] is about.
    ViewKey
);

/// Pattern: Memento – an ordered list of typed values, never JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewState(pub Vec<(ViewKey, Canonical)>);

impl ViewState {
    /// Nothing kept.
    pub const EMPTY: Self = Self(Vec::new());

    /// Keep `text` under `key`. The canonical text of a view entry is printable ASCII (the rest is escaped), so that it
    /// comes back byte for byte; a long text goes on under `<key>.more`.
    pub(crate) fn push(&mut self, key: &str, text: &str) {
        let escaped = escape(text);
        let mut name = key.to_owned();
        let mut rest = escaped.as_str();
        while !rest.is_empty() {
            let (head, tail) = rest.split_at(rest.len().min(CHUNK));
            let kind = BasicKind::of(BasicType::Text);
            let value = kind.and_then(|kind| kind.check(&Written::new(head)).ok());
            if let (Ok(key), Some(value)) = (ViewKey::parse(&name), value) {
                self.0.push((key, value));
            }
            name = format!("{key}{MORE}");
            rest = tail;
        }
    }

    /// Keep an item under `<prefix>-record` or `<prefix>-choice`.
    pub(crate) fn push_item(&mut self, prefix: &str, item: &ItemKey) {
        self.push(&format!("{prefix}-{}", item.sort_word()), &item.as_text());
    }

    /// Every entry as it was pushed, in order.
    pub(crate) fn entries(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for (key, value) in &self.0 {
            match (key.as_str().strip_suffix(MORE), out.last_mut()) {
                (Some(_), Some(last)) => last.1.push_str(value.as_str()),
                _ => out.push((key.as_str().to_owned(), value.as_str().to_owned())),
            }
        }
        for entry in &mut out {
            entry.1 = unescape(&entry.1);
        }
        out
    }

    /// The items kept under `prefix`, in order.
    pub(crate) fn items(&self, prefix: &str) -> Vec<ItemKey> {
        self.entries()
            .iter()
            .filter_map(|(key, text)| ItemKey::kept(prefix, key, text))
            .collect()
    }
}

/// The longest piece of one entry (below the limit of a one-line text).
const CHUNK: usize = 4000;
/// The tail of the key of a following piece.
const MORE: &str = ".more";
/// The empty text.
const NOTHING: &str = "\\e";

/// Printable ASCII stays; `\\` and every other character become `\\<hex>;`.
fn escape(text: &str) -> String {
    if text.is_empty() {
        return NOTHING.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii_graphic() && c != '\\' {
            out.push(c);
        } else {
            let _written = write!(out, "\\{:x};", u32::from(c));
        }
    }
    out
}

/// The way back of [`escape`].
fn unescape(text: &str) -> String {
    if text == NOTHING {
        return String::new();
    }
    let mut pieces = text.split('\\');
    let mut out = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        if let Some((hex, rest)) = piece.split_once(';') {
            out.extend(u32::from_str_radix(hex, 16).ok().and_then(char::from_u32));
            out.push_str(rest);
        }
    }
    out
}
