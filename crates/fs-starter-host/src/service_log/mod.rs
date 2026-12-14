//! The log of a module service: what the service prints (stdout and stderr) goes to `<state>/freesynergy/logs/<module>.log`, so a start
//! decision of a module (`without_people`, a catalog refusal, a wait) can be read in an installed run. Before, the starter sent both to
//! the null device and nothing could be seen.
//!
//! Pattern: Decorator (`LoggedStarter` is a `ServerStarter` that does what `fs_rpc::CommandStarter` does and adds the output file) +
//! Strategy (the clock and the place of the line `service-log-unavailable` are objects, so tests fix them).

mod clock;
mod file;
mod starter;
#[cfg(test)]
mod tests;

pub(crate) use starter::LoggedStarter;
