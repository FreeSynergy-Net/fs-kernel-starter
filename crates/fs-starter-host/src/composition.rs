//! What the build with module processes registers: the ONE list of the shipped binary (`main.rs`). The test host and the host tests
//! take the same file, so they run what ships.
//!
//! Pattern: Composition Root.

use fs_starter_host::open_setting::SettingsService;
use fs_starter_host::sources::{KeptServices, ReplacedServices};
use fs_starter_host::update::UpdateWatch;
use fs_starter_host::{Registered, Seat};

pub fn registered() -> Registered {
    Registered::default()
        .services(ReplacedServices)
        .keeper(KeptServices::default())
        .watch(UpdateWatch)
        .settings(SettingsService)
        .seat(Seat::Person)
}
