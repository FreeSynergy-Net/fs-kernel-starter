//! The fake `FormSource` of the attach tests: it knows some scopes and some forms, refuses a watch on what it does not know, and tells a
//! change to every sink whose scope covers it, behind the real capnp interface (test only).
//!
//! Pattern: Fake (a service with a script) + Observer (the sinks it tells).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use fs_kernel_interfaces::formsource_capnp::{change_sink, form_source};
use fs_rpc::Problem;

use super::watch_resume_fake::{Item, Sub, tell};

/// The scopes the fake knows (a watch on another one is refused) and the one form it cannot watch.
pub(super) const SCOPES: [&str; 2] = ["alpha", "beta"];
pub(super) const UNWATCHABLE: &str = "lanes@1.0.0";

#[derive(Default)]
pub(super) struct Hub {
    /// Every standing watch: its scope (`""` = every scope) and its sink.
    watches: RefCell<Vec<(String, change_sink::Client)>>,
    made: Cell<u128>,
}

impl Hub {
    /// How many watches stand.
    pub(super) fn standing(&self) -> usize {
        self.watches.borrow().len()
    }

    /// A change made in `scope` by ANOTHER connection: told to every watch of that scope and every watch of all scopes.
    pub(super) async fn make(&self, scope: &str) {
        self.made.set(self.made.get() + 1);
        let item: Item = (self.made.get(), "writer", "elsewhere");
        let sinks: Vec<_> = self
            .watches
            .borrow()
            .iter()
            .filter(|(s, _)| s.is_empty() || s == scope)
            .map(|(_, sink)| sink.clone())
            .collect();
        for sink in sinks {
            tell(&sink, item).await;
        }
    }
}

pub(super) struct Fake(pub(super) Rc<Hub>);

fn refused(kind: &str, detail: &str) -> capnp::Error {
    Problem::new(format!("form-source-{kind}"), kind, detail, 404).into_error()
}

#[allow(clippy::unused_async_trait_impl)] // the generated trait wants async methods
impl form_source::Server for Fake {
    async fn introduce(
        self: Rc<Self>,
        _: form_source::IntroduceParams,
        _: form_source::IntroduceResults,
    ) -> Result<(), capnp::Error> {
        Ok(())
    }

    async fn watch(
        self: Rc<Self>,
        p: form_source::WatchParams,
        mut r: form_source::WatchResults,
    ) -> Result<(), capnp::Error> {
        let p = p.get()?;
        if p.get_form()?.to_str()? == UNWATCHABLE {
            return Err(refused("unknown-form", "this form has no feed"));
        }
        let scope = p.get_scope()?.to_str()?.to_owned();
        if !scope.is_empty() && !SCOPES.contains(&scope.as_str()) {
            return Err(refused("unknown-scope", "no such scope"));
        }
        self.0.watches.borrow_mut().push((scope, p.get_sink()?));
        r.get().set_subscription(capnp_rpc::new_client(Sub));
        Ok(())
    }
}
