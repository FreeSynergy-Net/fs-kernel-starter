//! The fake module that has no owner yet: `FAKE_MODE=late` answers behind the waiting door of fs-rpc (`NotSetUpYet`: empty pages carrying the
//! notice `not-set-up-yet`, level 1) and hands over to its real doors after `FAKE_LATE_MS` (default 300), as a module does once "me" exists;
//! `FAKE_MODE=never` waits for ever. Any other mode serves its doors at once.
//!
//! Pattern: Decorator (the waiting door around the doors of the fake) + State (waiting -> ready, owned by `NotSetUpYet`).

use std::time::Duration;

use fs_kernel_interfaces::owner::OwnerProblem;
use fs_kernel_types::ProviderName;
use fs_kernel_types::contract_name::CheckedName;
use fs_rpc::{Caller, NotSetUpYet, PerConnection};

/// The doors the fake serves: its own, or the waiting door that hands them over later.
pub enum Door<P: PerConnection> {
    Now(P),
    Waiting(NotSetUpYet<P>),
}

impl<P: PerConnection + 'static> PerConnection for Door<P> {
    fn bootstrap(&mut self, caller: &Caller) -> capnp::capability::Client {
        match self {
            Self::Now(doors) => doors.bootstrap(caller),
            Self::Waiting(doors) => doors.bootstrap(caller),
        }
    }
}

/// `doors` as `mode` says (call inside the `LocalSet` of the service).
pub fn door<P: PerConnection + 'static>(mode: &str, doors: P) -> Door<P> {
    if mode != "late" && mode != "never" {
        return Door::Now(doors);
    }
    let waiting = NotSetUpYet::new(ProviderName::parse("fake").expect("a provider name"));
    waiting.told(OwnerProblem::NoMe {
        hint: "fs-starter me".into(),
    });
    let handle = waiting.clone();
    let late = mode == "late";
    let after = std::env::var("FAKE_LATE_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300);
    tokio::task::spawn_local(async move {
        if late {
            tokio::time::sleep(Duration::from_millis(after)).await;
            handle.hand_over(doors);
        } else {
            // never ready: the doors (and their heartbeat) stay alive, the owner never comes
            let _keep = doors;
            std::future::pending::<()>().await;
        }
    });
    Door::Waiting(waiting)
}
