//! The `McpEntry` of the starter over the bridge, and the wiring of all adapters into one value the host hands to `Parts`.
//! The lists (`seat.ai.reader` allow list, deny list of kinds) come ONLY from the data shipped with `fs-connection-mcp` (never from a path of the
//! person); a damaged list means no entry (fail closed). `fs-starter mcp --as <actor>` is always its own process: this value is built only for it.
//!
//! Pattern: Adapter (`fs_starter::McpEntry` over `fs_connection_mcp::Entry`) + Builder (the wiring).

use std::sync::Arc;

use fs_connection_mcp::{
    ActorName, Allowed, DenyKinds, Entry, Failure as BridgeFailure, HostProvided, ListFault,
    McpEntryGate, McpGate, RefusalCode, RouteTable, SeatDoor, SeatLink, SecretNames,
    SocketSeatLink, Voucher,
};
use fs_starter::{
    ActorName as StarterActor, Exit, Failure, McpEntry, StarterCode, SystemPlaces, keys,
};
use fs_types::coded::Coded;

use super::catalog::DeclaredCatalog;
use super::ledger::FileLedger;
use super::switch::{McpFlag, ServiceFlag, SettingsSwitch};

/// The allow list of the profile `seat.ai.reader` as the starter ships it (`data/mcp-allow-list.toml`, built in, never a path): `workflow.list`
/// and never `form.read` (the door never clears it for an AI seat). The bridge crate's own shipped list is empty; this is the site's list.
///
/// # Errors
/// [`ListFault`] only when the shipped file is damaged (the entry is then missing: fail closed).
pub fn shipped_allow_list() -> Result<Allowed, ListFault> {
    Allowed::from_host(&HostProvided::new(include_str!(
        "../../data/mcp-allow-list.toml"
    )))
}

/// The entry of the starter: the bridge, asked with the actor of `--as`.
pub struct StarterEntry(McpEntryGate);

fn failure_of(f: &BridgeFailure) -> Failure {
    let code = if f.code() == RefusalCode::MCP_DISABLED {
        Coded::new(StarterCode::McpDisabled)
    } else {
        Coded::new(StarterCode::McpMissing).with_text(keys::CAUSE, f.code().as_str())
    };
    Failure {
        exit: if f.exit() == 2 {
            Exit::USAGE
        } else {
            Exit::FAILED
        },
        code: code.erase(),
    }
}

impl McpEntry for StarterEntry {
    fn serve_mcp(&self, actor: &StarterActor) -> Result<(), Failure> {
        // the actor is the one given, parsed once into the bridge's own name (a name it does not accept is a wrong word)
        let name = ActorName::parse(actor.as_str()).map_err(|_| Failure {
            exit: Exit::USAGE,
            code: Coded::new(StarterCode::Usage)
                .with_text(keys::WORD, "--as")
                .erase(),
        })?;
        self.0.serve_mcp(&name).map_err(|f| failure_of(&f))
    }
}

/// Everything the host hands to `Parts` for `mcp`: the entry and the switch.
pub struct McpWiring<F: McpFlag> {
    entry: StarterEntry,
    switch: SettingsSwitch<F>,
}

impl<F: McpFlag + Clone + Send + Sync + 'static> McpWiring<F> {
    /// The wiring over a flag reader, the module folders of `catalog`, a seat link, a ledger and the person who started the process.
    /// `None` when a shipped list is damaged (no entry rather than an open one).
    #[must_use]
    pub fn with(
        flag: &F,
        catalog: DeclaredCatalog,
        secrets: SecretNames,
        link: Arc<dyn SeatLink>,
        ledger: FileLedger,
        voucher: Voucher,
    ) -> Option<Self> {
        let gate = McpGate::new(
            Arc::new(catalog),
            Arc::new(SeatDoor::new(link, secrets)),
            Arc::new(SettingsSwitch::over(flag.clone())),
            Arc::new(shipped_allow_list().ok()?),
            Arc::new(DenyKinds::shipped().ok()?),
            Arc::new(ledger),
        );
        Some(Self {
            entry: StarterEntry(McpEntryGate::new(Arc::new(gate), voucher)),
            switch: SettingsSwitch::over(flag.clone()),
        })
    }

    /// The entry for `Parts::mcp`.
    #[must_use]
    pub fn entry(&self) -> &StarterEntry {
        &self.entry
    }

    /// The switch for `Parts::mcp_switch`.
    #[must_use]
    pub fn switch(&self) -> &SettingsSwitch<F> {
        &self.switch
    }
}

/// The person who started the process, from the system's own variables (attribution only, never a right).
fn voucher_of_process() -> Option<Voucher> {
    ["USER", "LOGNAME", "USERNAME"]
        .into_iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .and_then(|name| Voucher::new(&name).ok())
}

impl McpWiring<ServiceFlag> {
    /// The wiring of the installed system: settings service, installed modules, the seat link over the module sockets ([`SocketSeatLink`]: narrows to the AI, fail closed), the ledger
    /// in the state folder. `None` without a state folder or a person name (the entry is then missing: `mcp-missing`).
    #[must_use]
    pub fn standard() -> Option<Self> {
        let secrets = SecretNames::new();
        let routes = RouteTable::new();
        let places = SystemPlaces::standard();
        Self::with(
            &ServiceFlag,
            DeclaredCatalog::standard(&places, secrets.clone()).with_routes(routes.clone()),
            secrets,
            Arc::new(SocketSeatLink::standard(Arc::new(routes))),
            FileLedger::standard()?,
            voucher_of_process()?,
        )
    }
}
