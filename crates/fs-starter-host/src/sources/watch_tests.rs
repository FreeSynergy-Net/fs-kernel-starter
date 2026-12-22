//! The watches the host places on one connection against a fake module (in this process, behind the real capnp interface): two scopes on
//! the SAME form key are two watches that do not mix, and a form the module cannot watch is said and left out.
//!
//! Pattern: Observer test (a counter per `Attach`; the fake filters by scope) + Fake (`watch_scoped_fake`).

use std::rc::Rc;

use fs_forms_run::ChangeCounter;
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::OnAttach;
use tokio::task::LocalSet;

use super::{Attach, Identity};
use crate::sources::watch_scoped_fake::{Fake, Hub, UNWATCHABLE};

const KEY: &str = "cards@1.4.0";

fn attach(forms: &[(&str, &str)], counter: &ChangeCounter) -> Attach {
    Attach {
        module: "cards".into(),
        me: Identity {
            program: "tasks".into(),
            instance: "watcher".into(),
        },
        forms: forms
            .iter()
            .map(|(f, s)| ((*f).to_owned(), (*s).to_owned()))
            .collect(),
        counter: counter.clone(),
    }
}

fn service() -> (Rc<Hub>, form_source::Client) {
    let hub = Rc::new(Hub::default());
    let client = capnp_rpc::new_client(Fake(Rc::clone(&hub)));
    (hub, client)
}

#[tokio::test(flavor = "current_thread")]
async fn two_scopes_on_the_same_key_are_two_watches_that_do_not_mix() {
    LocalSet::new()
        .run_until(async {
            let (hub, client) = service();
            // three watchers: only "alpha"; "" (every scope) and "alpha" on the SAME key; a scope the module does not know
            let (only_alpha, both, none) = (
                ChangeCounter::new(),
                ChangeCounter::new(),
                ChangeCounter::new(),
            );
            let mut held = Vec::new();
            for a in [
                attach(&[(KEY, "alpha")], &only_alpha),
                attach(&[(KEY, ""), (KEY, "alpha")], &both),
                attach(&[(KEY, "no-such")], &none),
            ] {
                held.push(a.attach(client.clone().client).await.unwrap());
            }
            assert_eq!(hub.standing(), 3, "the unknown scope is left out");
            assert_eq!((only_alpha.get(), both.get(), none.get()), (0, 0, 0));
            // a change in "alpha": the watcher of "alpha" once, the one with BOTH scopes twice (one per watch), the one of an unknown scope (left out, said) not at all
            hub.make("alpha").await;
            assert_eq!((only_alpha.get(), both.get(), none.get()), (1, 2, 0));
            hub.make("alpha").await;
            // each watch counts for itself: no sharing of a counter, no merging of two watches on one key
            assert_eq!((only_alpha.get(), both.get(), none.get()), (2, 4, 0));
            // a change in "beta": only the watch of every scope hears it, the watch of "alpha" does not
            hub.make("beta").await;
            assert_eq!((only_alpha.get(), both.get(), none.get()), (2, 5, 0));
            drop(held);
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_form_the_module_cannot_watch_is_left_out_and_the_other_watch_stays() {
    LocalSet::new()
        .run_until(async {
            let (hub, client) = service();
            // the first form is not watchable: the attach still succeeds and the second form is watched
            let counter = ChangeCounter::new();
            let a = attach(&[(UNWATCHABLE, "lanes:assignee"), (KEY, "")], &counter);
            let held = a.attach(client.client).await.unwrap();
            assert_eq!(hub.standing(), 1, "only the watchable form stands");
            hub.make("alpha").await;
            assert_eq!(counter.get(), 1);
            drop(held);
        })
        .await;
}
