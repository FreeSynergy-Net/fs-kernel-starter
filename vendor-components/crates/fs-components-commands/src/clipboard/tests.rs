//! The clipboard is touched only by the command that needs it, and a cut never loses the selection.
//!
//! Pattern: Test Spy (a clipboard and a surface that count what they are told).

use std::cell::RefCell;

use super::*;
use crate::blocks::export_blocks;

#[derive(Default)]
struct Spy {
    log: RefCell<Vec<&'static str>>,
    full: bool,
}

impl Clipboard for Spy {
    fn put(&self, _clip: &Clip) -> Result<(), ClipRefused> {
        self.log.borrow_mut().push("put");
        if self.full {
            Err(ClipRefused::NoClipboard)
        } else {
            Ok(())
        }
    }
    fn take(&self) -> Result<Clip, ClipRefused> {
        self.log.borrow_mut().push("take");
        Ok(Clip::plain("in"))
    }
}

struct Field {
    selected: String,
    read_only: bool,
    pasted: Vec<Clip>,
}

fn field(selected: &str, read_only: bool) -> Field {
    Field {
        selected: selected.into(),
        read_only,
        pasted: Vec::new(),
    }
}

impl ClipSurface for Field {
    fn copy(&self) -> Result<Clip, ClipRefused> {
        if self.selected.is_empty() {
            return Err(ClipRefused::NothingSelected);
        }
        Ok(Clip::plain(self.selected.as_str()))
    }
    fn can_change(&self) -> Result<(), ClipRefused> {
        if self.read_only {
            return Err(ClipRefused::ReadOnly);
        }
        Ok(())
    }
    fn remove_selection(&mut self) -> Result<(), ClipRefused> {
        self.selected.clear();
        Ok(())
    }
    fn paste(&mut self, clip: Clip) -> Result<(), ClipRefused> {
        self.pasted.push(clip);
        Ok(())
    }
    fn select_all(&mut self) -> Result<(), ClipRefused> {
        self.selected = "all".into();
        Ok(())
    }
}

#[test]
fn each_command_touches_the_clipboard_only_as_much_as_it_must() {
    for (command, expected) in [
        (EditCommand::Copy, vec!["put"]),
        (EditCommand::Cut, vec!["put"]),
        (EditCommand::Paste, vec!["take"]),
        (EditCommand::SelectAll, vec![]),
    ] {
        let spy = Spy::default();
        command.run(&mut field("a", false), &spy).expect("runs");
        assert_eq!(*spy.log.borrow(), expected, "{command:?}");
    }
}

#[test]
fn nothing_selected_or_read_only_leaves_the_clipboard_alone() {
    let spy = Spy::default();
    for command in [EditCommand::Copy, EditCommand::Cut] {
        assert_eq!(
            command.run(&mut field("", false), &spy),
            Err(ClipRefused::NothingSelected)
        );
    }
    for command in [EditCommand::Paste, EditCommand::Cut] {
        assert_eq!(
            command.run(&mut field("a", true), &spy),
            Err(ClipRefused::ReadOnly)
        );
    }
    assert!(spy.log.borrow().is_empty());
}

#[test]
fn a_cut_keeps_the_selection_when_the_clipboard_does_not_take_it() {
    let spy = Spy {
        full: true,
        ..Spy::default()
    };
    let mut f = field("a", false);
    assert_eq!(
        EditCommand::Cut.run(&mut f, &spy),
        Err(ClipRefused::NoClipboard)
    );
    assert_eq!(f.selected, "a");
    let mut f = field("a", false);
    assert!(EditCommand::Paste.run(&mut f, &NoClipboard).is_err());
    assert!(EditCommand::Cut.run(&mut f, &NoClipboard).is_err());
    assert!(f.pasted.is_empty() && f.selected == "a");
}

#[test]
fn the_four_are_commands_of_a_person_and_never_blocks() {
    let commands = clipboard_commands();
    let ids: Vec<&str> = commands.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, [CUT, COPY, PASTE, SELECT_ALL]);
    assert!(commands.iter().all(|c| EditCommand::of(&c.id).is_some()));
    assert_eq!(EditCommand::of(&CommandId::new("app.undo")), None);
    assert!(commands.iter().all(|c| c.human_only));
    assert_eq!(export_blocks(&commands).expect("valid").len(), 0);
}

#[test]
fn only_text_gives_its_content_out_and_a_log_never_sees_it() {
    let clip = |media: &str| Clip::new(MediaType(media.to_owned()), "secret");
    assert_eq!(clip("text/markdown").text(), Ok("secret"));
    assert_eq!(clip("image/png").text(), Err(ClipRefused::MediaNotTaken));
    assert!(!format!("{:?}", clip("text/plain")).contains("secret"));
}
