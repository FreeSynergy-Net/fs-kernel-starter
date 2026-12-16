//! Pattern: Test Double (Fake) – a module link that answers at once and records what it was asked: one board with one piece,
//! and a set of persons given one per page.

use std::cell::{Cell, RefCell};

use fs_interfaces::module::{Applied, Page, PageQuery, RecordView, Value};
use fs_interfaces::object::{Command, Dispatch, KindName, Node, Reply, TreeAsk};
use fs_types::contract_name::CheckedName;

#[derive(Default)]
pub struct FakeModules {
    pub asked: RefCell<Vec<TreeAsk>>,
    pub sent: RefCell<Vec<Command>>,
    pub paged: RefCell<Vec<(String, PageQuery)>>,
    /// The persons of the set.
    pub persons: Vec<&'static str>,
    /// The set never ends: every page names a next one.
    pub endless: bool,
    /// More records on every page, whatever limit was asked.
    pub crowd: Cell<usize>,
}

fn piece() -> Node {
    let mut piece = Node::new("Piece", "e2");
    piece.values.push(Value::new("name", "Pawn"));
    piece
}

impl Dispatch for FakeModules {
    fn send(&self, command: Command) -> Reply<'_, Applied> {
        self.sent.borrow_mut().push(command);
        Box::pin(async {
            let mut done = Applied::default();
            done.record = "e2".into();
            Ok(done)
        })
    }

    fn page<'a>(&'a self, kind: &'a KindName, query: PageQuery) -> Reply<'a, Page> {
        let at: usize = query.cursor.parse().unwrap_or(0);
        let mut page = Page::default();
        if let Some(name) = self.persons.get(at) {
            let mut record = RecordView::default();
            record.id = format!("person-{name}");
            record.values.push(Value::new("name", name));
            page.records.push(record);
        }
        for number in 0..self.crowd.get() {
            let mut record = RecordView::default();
            record.id = format!("crowd-{number}");
            page.records.push(record);
        }
        if self.endless || at + 1 < self.persons.len() {
            page.next = (at + 1).to_string();
        }
        self.paged
            .borrow_mut()
            .push((kind.as_str().to_owned(), query));
        Box::pin(async { Ok(page) })
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        let node = if ask.root == "e2" {
            piece()
        } else {
            let mut board = Node::new("Board", "board-1");
            board.children.push(piece());
            board
        };
        self.asked.borrow_mut().push(ask);
        Box::pin(async { Ok(node) })
    }
}
