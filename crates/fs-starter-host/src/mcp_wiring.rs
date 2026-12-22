//! What the host hands to `Parts` for MCP.
//!
//! Pattern: Null Object (window build: no entry, switch off) or Adapter (feature `mcp`: the bridge's wiring).

/// With the feature `mcp`: the adapters of the bridge.
#[cfg(feature = "mcp")]
mod bridge {
    use fs_starter::{McpEntry, McpOff, McpSwitch};

    use crate::mcp_adapters::{McpWiring, ServiceFlag};

    pub(crate) struct Wiring(Option<McpWiring<ServiceFlag>>);

    pub(crate) fn standard() -> Wiring {
        Wiring(McpWiring::standard())
    }

    pub(crate) fn entry(w: &Wiring) -> Option<&dyn McpEntry> {
        w.0.as_ref().map(|w| w.entry() as &dyn McpEntry)
    }

    pub(crate) fn switch(w: &Wiring) -> &dyn McpSwitch {
        w.0.as_ref()
            .map_or(&McpOff as &dyn McpSwitch, |w| w.switch() as &dyn McpSwitch)
    }
}

#[cfg(not(feature = "mcp"))]
mod window {
    use fs_starter::{McpEntry, McpOff, McpSwitch};

    pub(crate) struct Wiring;

    pub(crate) fn standard() -> Wiring {
        Wiring
    }

    pub(crate) fn entry(_: &Wiring) -> Option<&dyn McpEntry> {
        None
    }

    pub(crate) fn switch(_: &Wiring) -> &dyn McpSwitch {
        &McpOff
    }
}

#[cfg(feature = "mcp")]
pub(crate) use bridge::{entry, standard, switch};
#[cfg(not(feature = "mcp"))]
pub(crate) use window::{entry, standard, switch};
