//! Cut, copy, paste and select all, once for every program: the four commands `app.*`, the port of the surface that has the keyboard
//! ([`ClipSurface`]) and the port of the clipboard ([`Clipboard`]).
//!
//! What leaves the program: the selection of that surface, in its media type, and only when a PERSON runs Copy or Cut (menu line or
//! key). Paste reads the clipboard only when a person runs Paste and the surface takes a paste at all. Nothing else reads or writes
//! it. The four commands are [`crate::Command::human_only`]: never a block of a workflow. A window no person works in (a picture, a played
//! input, a run, a bot) is given [`NoClipboard`].
//!
//! Pattern: Command (invoker [`EditCommand::run`]) over two ports: Strategy ([`ClipSurface`], the receiver; [`ClipSurface::cut`] is
//! its Template method) and Adapter ([`Clipboard`], with the Null Object [`NoClipboard`]).

use fs_types::MediaType;

use crate::command::{Command, CommandId};
use crate::commands::Commands;
use crate::shortcut::Shortcut;

/// Cut the selection (Primary+X).
pub const CUT: &str = "app.cut";
/// Copy the selection (Primary+C).
pub const COPY: &str = "app.copy";
/// Paste (Primary+V).
pub const PASTE: &str = "app.paste";
/// Select all (Primary+A).
pub const SELECT_ALL: &str = "app.select-all";

/// A piece of content on its way: what it is, and the content itself (closed: only a text kind gives it out as text).
#[derive(Clone, PartialEq, Eq)]
pub struct Clip {
    media: MediaType,
    content: Box<str>,
}

impl Clip {
    /// Content of the kind `media`, as a surface or a clipboard hands it in.
    #[must_use]
    pub fn new(media: MediaType, content: impl Into<Box<str>>) -> Self {
        Self {
            media,
            content: content.into(),
        }
    }

    /// Plain text.
    #[must_use]
    pub fn plain(content: impl Into<Box<str>>) -> Self {
        Self::new(MediaType("text/plain".to_owned()), content)
    }

    /// What it is.
    #[must_use]
    pub fn media(&self) -> &MediaType {
        &self.media
    }

    /// The content as text, for the outer edge (a text clipboard, a text field).
    ///
    /// # Errors
    /// [`ClipRefused::MediaNotTaken`] when the content is not a kind of text.
    pub fn text(&self) -> Result<&str, ClipRefused> {
        if self.media.0.starts_with("text/") {
            Ok(&self.content)
        } else {
            Err(ClipRefused::MediaNotTaken)
        }
    }
}

/// The content is the person's: it never reaches a log.
impl std::fmt::Debug for Clip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Clip")
            .field("media", &self.media)
            .finish_non_exhaustive()
    }
}

/// Why nothing happened; the host says it, it is never silent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipRefused {
    /// Nothing is selected.
    NothingSelected,
    /// The surface can only be read.
    ReadOnly,
    /// This kind of data is not taken here.
    MediaNotTaken,
    /// The clipboard has nothing to give.
    Empty,
    /// There is no clipboard here, or it did not take the data.
    NoClipboard,
}

/// The clipboard of the system.
///
/// Pattern: Adapter (the system's clipboard behind two calls).
pub trait Clipboard {
    /// Keep `clip`.
    ///
    /// # Errors
    /// [`ClipRefused::NoClipboard`] or [`ClipRefused::MediaNotTaken`]; nothing was changed then.
    fn put(&self, clip: &Clip) -> Result<(), ClipRefused>;
    /// What is kept now.
    ///
    /// # Errors
    /// [`ClipRefused::Empty`] or [`ClipRefused::NoClipboard`].
    fn take(&self) -> Result<Clip, ClipRefused>;
}

/// No clipboard: the answer for every window no person works in.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoClipboard;

impl Clipboard for NoClipboard {
    fn put(&self, _clip: &Clip) -> Result<(), ClipRefused> {
        Err(ClipRefused::NoClipboard)
    }
    fn take(&self) -> Result<Clip, ClipRefused> {
        Err(ClipRefused::NoClipboard)
    }
}

/// The surface that has the keyboard: the host tells it what is wanted, it answers.
///
/// Pattern: Strategy (one object per kind of surface; the host never looks into its data).
pub trait ClipSurface {
    /// The selection, in the media type of the surface.
    ///
    /// # Errors
    /// [`ClipRefused::NothingSelected`].
    fn copy(&self) -> Result<Clip, ClipRefused>;
    /// Whether a paste or a removal can happen at all (asked BEFORE the clipboard is read or written for it).
    ///
    /// # Errors
    /// [`ClipRefused::ReadOnly`].
    fn can_change(&self) -> Result<(), ClipRefused>;
    /// Take the selection out.
    ///
    /// # Errors
    /// Why it stays.
    fn remove_selection(&mut self) -> Result<(), ClipRefused>;
    /// Put `clip` in.
    ///
    /// # Errors
    /// [`ClipRefused::MediaNotTaken`] for what it cannot read.
    fn paste(&mut self, clip: Clip) -> Result<(), ClipRefused>;
    /// Select everything.
    ///
    /// # Errors
    /// Why it cannot.
    fn select_all(&mut self) -> Result<(), ClipRefused>;

    /// Cut: the selection goes only after the clipboard has it.
    ///
    /// # Errors
    /// Any refusal of the steps; the selection is still there then.
    fn cut(&mut self, clipboard: &dyn Clipboard) -> Result<(), ClipRefused> {
        self.can_change()?;
        clipboard.put(&self.copy()?)?;
        self.remove_selection()
    }
}

/// One of the four commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditCommand {
    /// `app.cut`
    Cut,
    /// `app.copy`
    Copy,
    /// `app.paste`
    Paste,
    /// `app.select-all`
    SelectAll,
}

impl EditCommand {
    /// The command of `id`; `None` for every other id.
    #[must_use]
    pub fn of(id: &CommandId) -> Option<Self> {
        [
            (CUT, Self::Cut),
            (COPY, Self::Copy),
            (PASTE, Self::Paste),
            (SELECT_ALL, Self::SelectAll),
        ]
        .into_iter()
        .find_map(|(known, command)| (known == id.as_str()).then_some(command))
    }

    /// Run it for a person: call this only from a menu line or a key the person used.
    ///
    /// # Errors
    /// The refusal of the surface or of the clipboard.
    pub fn run(
        self,
        surface: &mut dyn ClipSurface,
        clipboard: &dyn Clipboard,
    ) -> Result<(), ClipRefused> {
        match self {
            Self::Cut => surface.cut(clipboard),
            Self::Copy => clipboard.put(&surface.copy()?),
            Self::Paste => {
                surface.can_change()?;
                surface.paste(clipboard.take()?)
            }
            Self::SelectAll => surface.select_all(),
        }
    }
}

/// The four commands with their words, symbols and keys, in the order of the Edit menu. They are not part of
/// [`crate::standard_commands`]: a host adds them where a surface can answer.
///
/// # Panics
/// Never: the shortcuts are constants that parse.
#[must_use]
pub fn clipboard_commands() -> Commands {
    [
        (CUT, "shell-cut", "edit-cut", "Primary+X"),
        (COPY, "shell-copy", "edit-copy", "Primary+C"),
        (PASTE, "shell-paste", "edit-paste", "Primary+V"),
        (
            SELECT_ALL,
            "shell-select-all",
            "edit-select-all",
            "Primary+A",
        ),
    ]
    .into_iter()
    .fold(Commands::new(), |all, (id, label, icon, keys)| {
        all.with(
            Command::new(id, label)
                .icon(icon)
                .shortcut(Shortcut::parse(keys).expect("a constant shortcut parses"))
                .for_people_only(),
        )
    })
}

#[cfg(test)]
mod tests;
