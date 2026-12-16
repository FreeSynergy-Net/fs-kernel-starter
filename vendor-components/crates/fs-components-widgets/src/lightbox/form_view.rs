//! The lightbox as a [`FormView`] of the form `tiles@^1.1.0`: every record is one slide, in the order the source gives (the same as
//! `tile-grid`, so both step alike). `preview` is the picture, `label` the caption, the count is the box's own. A record without a
//! preview is announced, not skipped.
//!
//! The slide shown is the choice of the page under the name of the place: another place chooses and the box follows, a step in the
//! box chooses ([`ChoosingRows`], the same as every list). A click on the picture or Enter sends `activate`, a right click or the
//! Menu key `menu`. The box is a place of the page, so it has no close button.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (`FormInput` in, [`Media`] out).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::keys::{Key, KeyEvent};

use super::{Bindings, Labels, LightBox, Media, Outcome};
use crate::row_commands::{ChoosingRows, RowEvents};

/// The widget this view is (`widget` of the block `lightbox`).
pub const WIDGET: &str = "Lightbox";

/// The height of the box where the place gives none, in pixels.
const HEIGHT: f32 = 360.0;

/// [`slides_said`] for a caller without sentences.
pub fn slides(input: &FormInput) -> Vec<Media> {
    slides_said(input, &str::to_owned)
}

/// The slides of `input`, one per record, in order; `say` words the references that have no name.
pub fn slides_said(input: &FormInput, say: &dyn Fn(&str) -> String) -> Vec<Media> {
    input
        .rows
        .iter()
        .map(|row| {
            let caption = &row.label_in("label", say);
            match row.plain("preview") {
                Some(source) => Media::picture(&row.key, source, caption),
                None => Media::other(&row.key, caption),
            }
        })
        .collect()
}

/// The words of the box in the language of the window; English where the host has none.
fn labels(ctx: &DrawCtx) -> Labels {
    let word = |key: &str, english: &str| said_or((ctx.say)(key), key, english);
    let mut l = Labels::default();
    l.prev = word("lightbox.prev", &l.prev);
    l.next = word("lightbox.next", &l.next);
    l.unavailable = word("lightbox.unavailable", &l.unavailable);
    l.not_a_picture = word("lightbox.not-a-picture", &l.not_a_picture);
    l.empty = word("lightbox.empty", &l.empty);
    l
}

unit_view! {
    /// The view of the block `lightbox`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let rows: Arc<dyn RowEvents> = Arc::new(ChoosingRows::in_window(&ctx));
        let heard = Arc::clone(&rows);
        let shown = LightBox::new(slides_said(&input, &*ctx.say))
            .labels(labels(&ctx))
            .keys(Bindings::default())
            .embedded()
            .rows(rows)
            .on_outcome(Arc::new(move |outcome| {
                if let Outcome::Shown(key) = outcome {
                    heard.choose(key);
                }
            }));
        Box::new(MountedSlides {
            shown,
            ctx,
            rows: Mutex::new(input.rows),
        })
    }
}

/// The box, the context and the records it shows.
struct MountedSlides {
    shown: LightBox,
    ctx: DrawCtx,
    rows: Mutex<Vec<FormRow>>,
}

impl MountedSlides {
    /// Show what the page has chosen (nothing chosen, or a record of another list: the slide stays).
    fn follow(&self) {
        if let Some(key) = self.ctx.scope.chosen(self.ctx.place.scope_name()) {
            self.shown.follow(&key);
        }
    }
}

impl BlincMounted for MountedSlides {
    fn build(&self, width: f32, height: f32) -> Div {
        self.follow();
        let height = if height > 0.0 { height } else { HEIGHT };
        div().w(width).h(height).child(self.shown.build())
    }
}

impl Mounted for MountedSlides {
    fn refresh(&self, input: FormInput) {
        self.shown.set_items(slides_said(&input, &*self.ctx.say));
        let before = {
            let mut rows = self.rows.lock().unwrap_or_else(PoisonError::into_inner);
            std::mem::replace(&mut *rows, input.rows.clone())
        };
        ChoosingRows::in_window(&self.ctx).drop_removed(&before, &input);
    }

    fn key(&self, key: Key) -> bool {
        self.follow();
        self.shown.press(&KeyEvent::new(key)) != Outcome::Ignored
    }
}
