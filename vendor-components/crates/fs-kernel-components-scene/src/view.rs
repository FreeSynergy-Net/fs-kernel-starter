//! Pattern: Composite – the element of the block: the picture, the labels above it, or the state that says why there is none.
//!
//! The picture goes to Blinc as raw bytes (`DrawContext::draw_rgba_pixels`): Blinc uploads them as they are into a texture
//! without an sRGB view and draws into its target without one, so the engine's sRGB bytes arrive unchanged (no second
//! encoding or decoding). Menus laid over this element stay above it.

use blinc_core::Rect;
use blinc_layout::canvas::{Canvas, canvas};
use blinc_layout::div::{Div, div};
use blinc_layout::text::text;
use fs_components_core::states::EmptyState;

use crate::SceneMount;
use crate::board::State;

/// CSS of the block: only theme variables.
pub const STYLES: &str = r"
.fs-scene { overflow: hidden; }
.fs-scene-label { padding: 1px 6px; border-radius: var(--radius-default); background: var(--surface-elevated); color: var(--text-primary); font-size: var(--text-sm); }
";

/// The words of the block; this crate has none of its own.
#[derive(Clone, Debug, Default)]
pub struct SceneWords {
    /// While there is no picture yet.
    pub loading: String,
    /// When the scene cannot be shown.
    pub unavailable: String,
    /// The button that opens it again.
    pub retry: String,
}

/// The element of one `scene` block.
pub struct SceneView {
    id: String,
    mount: SceneMount,
    words: SceneWords,
}

impl SceneView {
    /// A view of the mounted block; element ids begin with `id`.
    pub fn new(id: &str, mount: SceneMount, words: SceneWords) -> Self {
        Self {
            id: id.to_owned(),
            mount,
            words,
        }
    }

    /// The element, `width` x `height` logical pixels. The picture is stretched to that room.
    pub fn build(&self, width: f32, height: f32) -> Div {
        let root = div().id(&self.id).class("fs-scene").w(width).h(height);
        let board = self.mount.board();
        match board.state() {
            State::Running => self.running(root, width, height),
            // The canvas without room keeps the block stepping while there is no picture.
            State::Loading => root
                .child(self.driver(0.0, 0.0))
                .child(EmptyState::new(&self.words.loading).id(&self.id).build()),
            State::Unavailable => root.child(self.driver(0.0, 0.0)).child(
                EmptyState::new(&self.words.unavailable)
                    .id(&self.id)
                    .action(&self.words.retry, move || board.ask_retry())
                    .build(),
            ),
        }
    }

    /// The canvas that steps the block at every paint and draws the newest picture.
    fn driver(&self, width: f32, height: f32) -> Canvas {
        let mount = self.mount.clone();
        let board = self.mount.board();
        let room = width > 0.0 && height > 0.0;
        canvas(move |ctx, bounds| {
            if !room {
                mount.paint(0.0, 0.0);
                return;
            }
            mount.paint(bounds.width, bounds.height);
            if let Some(picture) = mount.board().picture() {
                ctx.draw_rgba_pixels(
                    &picture.rgba,
                    picture.width,
                    picture.height,
                    Rect::new(0.0, 0.0, bounds.width, bounds.height),
                );
            }
        })
        .redraw_while(move || board.state() != State::Unavailable)
        .w(width)
        .h(height)
    }

    /// The layer on top of picture and labels that hears the raw input.
    fn input(&self, width: f32, height: f32) -> Div {
        let layer = div().absolute().left(0.0).top(0.0).w(width).h(height);
        self.mount.events().into_iter().fold(layer, |layer, event| {
            let mount = self.mount.clone();
            layer.on_event(event, move |context| mount.event(context))
        })
    }

    #[allow(clippy::cast_precision_loss)] // picture sides are at most a few thousand pixels
    fn running(&self, root: Div, width: f32, height: f32) -> Div {
        let board = self.mount.board();
        let Some(picture) = board.picture() else {
            return root;
        };
        // Anchors are in pixels of the picture; the room may be another size (display scale, a resize not settled yet).
        let (sx, sy) = (width / picture.width as f32, height / picture.height as f32);
        let drawn = root.relative().child(self.driver(width, height));
        board
            .labels()
            .into_iter()
            .fold(drawn, |root, label| {
                root.child(
                    div()
                        .absolute()
                        .left(label.x * sx)
                        .top(label.y * sy)
                        .class("fs-scene-label")
                        .child(text(label.text).no_wrap()),
                )
            })
            .child(self.input(width, height))
    }
}
