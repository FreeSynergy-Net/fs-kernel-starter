//! The block `select` as a [`FormView`] of the form `rows@^1.0.0`: the records of the source are the options (the key is the IRI, the
//! channel `label` is `option-label`), the choice goes to the page scope, the trigger `create` offers "New ..." and opens the command
//! dialog of the host.
//!
//! The place sets the rest by name (`options`, one mechanism for every block): `scope` is the name of the scope (`boards`,
//! `calendars`), `what` the word of the kind of record, `multiple`, `filter` and `suggest` the properties of the contract,
//! `after-removal` and `at-start` which record is chosen when the chosen one is gone and when the page starts.
//!
//! Pattern: Adapter (rows in, [`Select`] out, the choice out through the [`PageScope`], `create` out through the write port). The page
//! scope comes with the context (`DrawCtx::scope`, the same as for the lists) or is given to the view ([`View::with_scope`]).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;
use fs_components_core::page_scope::PageScope;

use super::form_create::{can_create, entries_of, open};
use super::from_rows::{choice_of, wait_of};
use super::{Labels, Props, Select, Wait};

/// The widget this view is (`widget` of the block `select`).
pub const WIDGET: &str = "Select";

/// The view of the block `select`.
#[derive(Clone, Debug, Default)]
pub struct View {
    scope: Option<Arc<dyn PageScope>>,
}

impl View {
    /// A view whose choices go to `scope`, whatever the context carries.
    #[must_use]
    pub fn with_scope(scope: Arc<dyn PageScope>) -> Self {
        Self { scope: Some(scope) }
    }
}

impl FormView for View {
    fn widget(&self) -> &'static str {
        WIDGET
    }
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let scope = self.scope.clone().unwrap_or_else(|| Arc::clone(&ctx.scope));
        Box::new(MountedSelect::new(&input, ctx, &scope))
    }
}

fn on(ctx: &DrawCtx, name: &str) -> bool {
    ctx.place.options.get(name).is_some_and(|v| v == "true")
}

struct Held {
    ctx: DrawCtx,
    scope: Arc<dyn PageScope>,
    select: Select,
    offers_create: bool,
}

impl Held {
    /// `started`: the select this one replaces already made its start (`at-start` is asked once).
    fn make(
        input: &FormInput,
        ctx: &DrawCtx,
        scope: &Arc<dyn PageScope>,
        started: bool,
    ) -> (Select, bool) {
        let what = said_or((ctx.say)("select.what"), "select.what", "record");
        let props = Props::default()
            .multiple(on(ctx, "multiple"))
            .filter(on(ctx, "filter"))
            .suggest(on(ctx, "suggest"));
        let labels = Labels::named(&ctx.locale, &what);
        let offers = can_create(ctx);
        let choice = choice_of(input, ctx, scope, props, started);
        let mut select = Select::over(choice, &labels).id("select");
        if offers {
            let (ctx, scope) = (ctx.clone(), Arc::clone(scope));
            select = select.on_create_with(move |me| open(&ctx, &scope, me, "select-trigger"));
        }
        (select, offers)
    }
}

/// The mounted select.
struct MountedSelect(Mutex<Held>);

impl MountedSelect {
    fn new(input: &FormInput, ctx: DrawCtx, scope: &Arc<dyn PageScope>) -> Self {
        let (select, offers_create) = Held::make(input, &ctx, scope, false);
        Self(Mutex::new(Held {
            ctx,
            scope: Arc::clone(scope),
            select,
            offers_create,
        }))
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl BlincMounted for MountedSelect {
    fn build(&self, width: f32, _height: f32) -> Div {
        let select = self.held().select.clone().fit(width);
        div().w(width).child(select.build())
    }
}

impl Mounted for MountedSelect {
    /// New rows: the options change; the choice stays where it is still an option. While the source is read (or failed) the options
    /// and the choice stay and the scope is not touched. When the host now allows or forbids `create`, the select is made again (the
    /// offer is part of how it is built). The held lock is never kept while the scope or a listener is called: a listener may read
    /// the source again.
    fn refresh(&self, input: FormInput) {
        let (select, ctx, scope, same) = {
            let held = self.held();
            let same = can_create(&held.ctx) == held.offers_create;
            (
                held.select.clone(),
                held.ctx.clone(),
                Arc::clone(&held.scope),
                same,
            )
        };
        if same {
            match wait_of(&input) {
                Wait::Ready => select.set_entries(entries_of(&input, &ctx)),
                wait => select.set_wait(wait),
            }
        } else {
            let started = select.slot().started();
            let (select, offers) = Held::make(&input, &ctx, &scope, started);
            let old = {
                let mut held = self.held();
                held.offers_create = offers;
                std::mem::replace(&mut held.select, select)
            };
            drop(old); // signs the old select off from the scope, outside the lock
        }
    }
}
