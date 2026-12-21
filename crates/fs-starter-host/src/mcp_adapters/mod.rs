//! The adapters of the MCP bridge (feature `mcp`, order M1b): the ports of `fs-connection-mcp` ([`Catalog`], [`Door`], [`Switch`], [`Ledger`]) over what
//! the host already has: the command registry of `--list-commands`, the human-only setting `fs.mcp.enabled`, the state folder and the door of a module.
//! The kernel crate `fs-starter` knows only its trait `McpEntry`; nothing of rmcp or schemars is named outside this folder.
//!
//! Pattern: Adapter (one file per port) behind Ports (Hexagonal); the lists come only from shipped data (never from a path of the person).
//!
//! [`Catalog`]: fs_connection_mcp::Catalog
//! [`Door`]: fs_connection_mcp::Door
//! [`Switch`]: fs_connection_mcp::Switch
//! [`Ledger`]: fs_connection_mcp::Ledger

mod catalog;
mod door;
mod entry;
mod ledger;
mod routes;
mod secrets;
mod socket_link;
mod switch;

pub use catalog::DeclaredCatalog;
pub use door::{LinkAnswer, LinkFault, NoSeatLink, SeatDoor, SeatLink};
pub use entry::{McpWiring, StarterEntry};
pub use ledger::FileLedger;
pub use routes::{Route, Routes};
pub use secrets::SecretNames;
pub use socket_link::{SocketSeatLink, Sockets};
pub use switch::{McpFlag, ServiceFlag, SettingsSwitch, flag_in};
