//! The choice of a place over a source: what the place sets (`scope`, `after-removal`, `at-start`) and the rows of the source.
//!
//! Pattern: Factory Method — the ONE place that reads these settings, for the dropdown (`form_view.rs`) and for the names of a
//! frame (`record_names.rs`).

use std::sync::Arc;

use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::DrawCtx;
use fs_components_core::page_scope::PageScope;
use fs_components_core::states::Load;

use super::choice::Choice;
use super::form_create::entries_of;
use super::model::{Props, Wait};
use super::{AFTER_REMOVAL_DEFAULT, AT_START_DEFAULT, after_removal_named, at_start_named};

/// `input.load` as the choice knows it: only Loading and Failed hold the choice; Empty, Partial and Ready are answers.
pub(super) fn wait_of(input: &FormInput) -> Wait {
    match &input.load {
        Load::Loading => Wait::Loading,
        Load::Failed(why) => Wait::Failed(why.clone()),
        _ => Wait::Ready,
    }
}

/// `started`: the choice this one replaces already made its start (`at-start` is asked once).
pub(super) fn choice_of(
    input: &FormInput,
    ctx: &DrawCtx,
    scope: &Arc<dyn PageScope>,
    props: Props,
    started: bool,
) -> Choice {
    let word = |name: &str, default: &'static str| {
        ctx.place
            .options
            .get(name)
            .map_or(default, String::as_str)
            .to_owned()
    };
    let mut choice = Choice::new(ctx.place.scope_name(), entries_of(input, ctx), props);
    {
        let mut state = choice.slot();
        state.set_after_removal(after_removal_named(&word(
            "after-removal",
            AFTER_REMOVAL_DEFAULT,
        )));
        state.set_at_start(at_start_named(&word("at-start", AT_START_DEFAULT)));
        state.set_wait(wait_of(input));
        if started {
            state.mark_started();
        }
    }
    choice.attach(Arc::clone(scope));
    choice
}
