//! Pattern: Strategy – how the block gets its picture from the modules: a tree from a root, or a flat set from a scope.

use fs_interfaces::module::{PageQuery, Value};
use fs_interfaces::object::{Dispatch, KindName, Node, ObjectRef, Reply, TreeAsk};
use fs_kernel_scene_stage::vocabulary::{FORM, field, kind};
use fs_types::contract_name::CheckedName;

use crate::Subject;
use crate::asked::asked;
use crate::objects::Seen;

/// A set is read page by page, at most this many pages. What lies behind is left out and said in the host's `problem`.
const MAX_PAGES: usize = 20;
/// The records asked per page.
const PAGE_SIZE: u32 = 100;
/// The most records one scene takes, also from a module that gives more than was asked. This crate's own number: the
/// maximum of the `tree` door is the module's and is not part of the contract.
const MAX_RECORDS: usize = 2000;

/// One answer: the object tree, and why it is not all there is (for the log).
pub(crate) struct Answer {
    pub(crate) tree: Node,
    pub(crate) cut: Option<String>,
}

/// A question on its way: `parent` `None` = the whole scene, else the parent under which the answer is put.
pub(crate) struct Question<'d> {
    pub(crate) parent: Option<String>,
    pub(crate) reply: Reply<'d, Answer>,
}

/// Pattern: Strategy – one way of asking for what the block shows.
pub(crate) trait Source {
    /// Ask for the whole picture.
    fn all<'d>(&self, dispatch: &'d dyn Dispatch) -> Question<'d>;

    /// Ask again after `record` changed; `seen` is what the picture knows of it.
    fn changed<'d>(
        &self,
        dispatch: &'d dyn Dispatch,
        record: &str,
        seen: Option<&Seen>,
    ) -> Question<'d>;
}

/// The one place that turns the description's [`Subject`] into its object.
pub(crate) fn source(kind: &KindName, subject: &Subject) -> Box<dyn Source> {
    match subject {
        Subject::Tree { root, depth } => Box::new(FromRoot {
            kind: kind.clone(),
            root: root.clone(),
            depth: *depth,
        }),
        Subject::Set { scope } => Box::new(FromScope {
            kind: kind.clone(),
            scope: scope.clone(),
        }),
    }
}

/// A root object and what hangs below it: `tree`.
struct FromRoot {
    kind: KindName,
    root: String,
    depth: u32,
}

impl FromRoot {
    fn ask<'d>(
        &self,
        dispatch: &'d dyn Dispatch,
        kind: &KindName,
        record: &str,
    ) -> Reply<'d, Answer> {
        let ask = TreeAsk::new(
            &ObjectRef::new(kind.clone(), record),
            FORM,
            self.depth,
            asked(),
        );
        let reply = dispatch.tree(ask);
        Box::pin(async {
            Ok(Answer {
                tree: reply.await?,
                cut: None,
            })
        })
    }
}

impl Source for FromRoot {
    fn all<'d>(&self, dispatch: &'d dyn Dispatch) -> Question<'d> {
        Question {
            parent: None,
            reply: self.ask(dispatch, &self.kind, &self.root),
        }
    }

    /// The changed subtree by its id; the root or an unknown record asks for everything.
    fn changed<'d>(
        &self,
        dispatch: &'d dyn Dispatch,
        record: &str,
        seen: Option<&Seen>,
    ) -> Question<'d> {
        match seen {
            // The kind comes off the wire (the host remembered it as text): parsed here, once; a word that is no kind asks for everything.
            Some(seen) if record != self.root => match KindName::parse(&seen.of) {
                Ok(of) => Question {
                    parent: Some(seen.parent.clone()),
                    reply: self.ask(dispatch, &of, record),
                },
                Err(_) => self.all(dispatch),
            },
            _ => self.all(dispatch),
        }
    }
}

/// The records of a scope, side by side under a grouping of the host's own: `page`.
struct FromScope {
    kind: KindName,
    scope: String,
}

impl Source for FromScope {
    fn all<'d>(&self, dispatch: &'d dyn Dispatch) -> Question<'d> {
        let (record_kind, scope) = (self.kind.clone(), self.scope.clone());
        let reply = Box::pin(async move {
            let mut records = Vec::new();
            let mut cursor = String::new();
            let mut over = false;
            for _ in 0..MAX_PAGES {
                let mut query = PageQuery::default();
                FORM.clone_into(&mut query.form);
                query.scope.clone_from(&scope);
                query.cursor = cursor;
                query.limit = PAGE_SIZE;
                let page = dispatch.page(&record_kind, query).await?;
                let room = MAX_RECORDS - records.len();
                over = page.records.len() > room;
                records.extend(
                    page.records
                        .iter()
                        .take(room)
                        .map(|record| Node::of_record(record_kind.as_str(), record)),
                );
                cursor = page.next;
                if cursor.is_empty() || records.len() == MAX_RECORDS {
                    break;
                }
            }
            let cut = (over || !cursor.is_empty()).then(|| {
                format!("the set is cut: at most {MAX_RECORDS} records and {MAX_PAGES} pages")
            });
            let mut tree = Node::grouping(kind::GROUP, records);
            // Said as a scene field too: without it the renderer takes the grouping for an object and shows a marker.
            tree.values.push(Value::new(field::KIND, kind::GROUP));
            Ok(Answer { tree, cut })
        });
        Question {
            parent: None,
            reply,
        }
    }

    /// A flat set has no subtree to ask by id (and no `tree` door for it): the set is read again.
    fn changed<'d>(&self, dispatch: &'d dyn Dispatch, _: &str, _: Option<&Seen>) -> Question<'d> {
        self.all(dispatch)
    }
}
