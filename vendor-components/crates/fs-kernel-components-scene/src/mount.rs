//! Pattern: Active Object (thread-confined) – one open `scene` block that steps itself.
//!
//! Deviation: it has no thread of its own; the paint of its view drives it, on the UI thread. A visible canvas is painted
//! every vsync, so a running block gets one host frame per paint.
//!
//! Known cost: `step` runs on the UI thread, so a paint waits for the engine's picture (at most 250 ms, 5 s right after
//! the stream was opened or the scene changed). With the engine on its own thread this is short. If it shows as stutter,
//! the next step is a "ready" poll in `FrameSource`, not a second thread here.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use blinc_core::events::EventType;
use blinc_layout::event_handler::EventContext;
use fs_kernel_scene_frame::FrameSize;

use crate::board::{Label, State};
use crate::input::Input;
use crate::{Board, SceneHost};

/// Paints closer together than this share one host frame (several canvases in one window frame, offscreen captures).
const SAME_FRAME: Duration = Duration::from_millis(1);

/// The host of one block with what drives it. Every clone is the same block.
#[derive(Clone)]
pub struct SceneMount {
    host: Rc<RefCell<SceneHost<'static>>>,
    board: Board,
    input: Input,
    last: Rc<Cell<Option<Instant>>>,
    /// What the view was last built from; labels and the state are elements, so a change needs a new tree.
    built: Rc<RefCell<(State, Vec<Label>)>>,
}

impl SceneMount {
    /// Take over an opened host. The program host owns the one `Dispatch` for the whole process.
    pub fn new(host: SceneHost<'static>) -> Self {
        let board = host.board();
        Self {
            host: Rc::new(RefCell::new(host)),
            board,
            input: Input::default(),
            last: Rc::default(),
            built: Rc::default(),
        }
    }

    /// What the view reads.
    pub fn board(&self) -> Board {
        self.board.clone()
    }

    /// Why the block is unavailable or a change was refused, for the log.
    pub fn problem(&self) -> Option<String> {
        let host = self.host.try_borrow().ok()?;
        host.problem().map(str::to_owned)
    }

    /// A record changed (the module's change notice).
    pub fn changed(&self, record: &str) {
        if let Ok(mut host) = self.host.try_borrow_mut() {
            host.changed(record);
        }
    }

    /// A Blinc event on the picture; kept until the next host frame.
    pub fn event(&self, event: &EventContext) {
        self.input.take(event);
    }

    pub(crate) fn events(&self) -> Vec<EventType> {
        self.input.events()
    }

    /// One paint of the view, `width` x `height` logical pixels (`0` = the block has no picture room yet).
    pub fn paint(&self, width: f32, height: f32) {
        // A paint inside a paint does nothing.
        let Ok(mut host) = self.host.try_borrow_mut() else {
            return;
        };
        let now = Instant::now();
        let delta = match self.last.get() {
            Some(last) if now.duration_since(last) < SAME_FRAME => return,
            Some(last) => now.duration_since(last),
            None => Duration::ZERO,
        };
        self.last.set(Some(now));
        if width > 0.0 && height > 0.0 {
            let size = physical(width, height, host.scale_milli());
            host.resize(size);
        }
        host.step(delta, self.input.drain());
        self.input.picture_is(
            self.board
                .picture()
                .map_or((0, 0), |picture| (picture.width, picture.height)),
        );
        self.rebuild_if_changed();
    }

    fn rebuild_if_changed(&self) {
        let now = (self.board.state(), self.board.labels());
        if *self.built.borrow() != now {
            *self.built.borrow_mut() = now;
            blinc_layout::widgets::request_rebuild();
        }
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // positive, a few thousand at most
fn physical(width: f32, height: f32, scale_milli: u32) -> FrameSize {
    #[allow(clippy::cast_precision_loss)]
    let scale = scale_milli as f32 / 1000.0;
    FrameSize {
        width: (width * scale).round().max(1.0) as u32,
        height: (height * scale).round().max(1.0) as u32,
    }
}
