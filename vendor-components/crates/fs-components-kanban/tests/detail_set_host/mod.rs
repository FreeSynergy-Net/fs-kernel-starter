//! The module, the window and the board the tests of the button "set" run against.
//!
//! Pattern: Test Double (a recording host and window) + Builder (`opened`).
#![allow(clippy::pedantic)]

use std::sync::{Arc, Mutex};

use fs_components_core::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_core::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_core::menu::MenuLine;
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::states::Load;
use fs_components_kanban::View;
use fs_components_styles::StyleId;

use crate::board_common::Rig;

/// What stands in the way of the command `task.edit`.
#[derive(Clone, Copy, PartialEq)]
pub enum Lock {
    No,
    Line,
    Field,
    Hidden,
}

/// A module with `task.delete` (a confirmation, no fields) and `task.edit`, which asks for `due` and `notes` - nothing writes the
/// assignee.
pub struct Host {
    lock: Lock,
    pub fired: Mutex<Vec<String>>,
}

impl Host {
    pub fn new(lock: Lock) -> Arc<Self> {
        Arc::new(Self {
            lock,
            fired: Mutex::default(),
        })
    }
}

impl FormWrite for Host {
    fn can(&self, _: &str, _: Option<&str>) -> bool {
        false
    }

    fn send(&self, _: &str, _: Option<&str>, _: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }

    fn menu_lines(&self, _: Option<&str>) -> Vec<MenuLine> {
        let edit = MenuLine::plain("task.edit".into());
        let edit = if self.lock == Lock::Line {
            edit.locked(WriteRefused::new("locked"))
        } else {
            edit
        };
        vec![MenuLine::plain("task.delete".into()), edit]
    }

    fn ask_of(&self, g: Gesture<'_>, _: Option<&str>) -> Result<Option<CommandAsk>, WriteRefused> {
        if g.entry != Some("task.edit") {
            return Ok(Some(CommandAsk::default()));
        }
        let items = ["due", "notes"]
            .map(|name| {
                let mut field = AskField::new(name, AskKind::default(), name);
                field.hidden = self.lock == Lock::Hidden;
                field.locked = (self.lock == Lock::Field).then(|| WriteRefused::new("locked"));
                AskItem::Field(field)
            })
            .to_vec();
        Ok(Some(CommandAsk {
            title: "Edit task".into(),
            items,
            confirm: None,
        }))
    }

    fn fire(
        &self,
        g: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.fired.lock().unwrap().push(format!(
            "{}:{}:{}:{}",
            g.entry.unwrap_or(g.trigger),
            record.unwrap_or_default(),
            g.answered,
            args.len()
        ));
        Ok(WriteDone::default())
    }
}

/// Keeps the questions the window was asked to show.
#[derive(Default)]
pub struct Asked(pub Mutex<Vec<AskRequest>>);

impl Overlays for Asked {
    fn open_menu(&self, _: MenuRequest) {}

    fn ask(&self, req: AskRequest) {
        self.0.lock().unwrap().push(req);
    }

    fn toast(&self, _: &str, _: bool) {}
}

fn channel(name: &str, fields: &[&str]) -> ChannelInfo {
    ChannelInfo {
        name: name.into(),
        fields: fields
            .iter()
            .map(|f| FieldInfo::new(*f, "field-text"))
            .collect(),
        choices: Vec::new(),
    }
}

/// One card without any value: the lines are due, assignee, description (set-0, set-1, set-2).
pub fn input() -> FormInput {
    FormInput {
        form: "cards-in-columns@1.4.0".into(),
        rows: vec![FormRow::of("b", &[("title", "Plain"), ("column", "todo")])],
        channels: vec![
            ChannelInfo {
                choices: vec![("todo".into(), "To do".into())],
                ..channel("column", &[])
            },
            channel("facts", &["due"]),
            channel("description", &["notes"]),
            channel("assignee", &["owner"]),
        ],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

pub type Mount = Arc<dyn fs_components_core::form_view::BlincMounted>;

pub fn opened(host: Arc<Host>) -> (Rig, Mount, Arc<Asked>) {
    let asked = Arc::new(Asked::default());
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(str::to_owned),
        fs_components_words::Locale::english(),
        host,
        Arc::new(input),
    )
    .with_overlays(asked.clone());
    let view: Mount = Arc::from(View.mount(input(), ctx));
    let mut rig = Rig::mounted(view.clone(), 1100.0, 640.0);
    rig.click("fs-board-card-b");
    (rig, view, asked)
}

pub fn state(rig: &Rig, id: &str) -> Option<String> {
    let node = rig
        .tree
        .query_by_id(id)
        .unwrap_or_else(|| panic!("no element {id}"));
    rig.tree
        .element_registry()
        .attribute(node, "data-state")
        .map(|v| v.to_string())
}
