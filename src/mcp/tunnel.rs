//! Public tunnels and relays are disabled in this fork.
//!
//! The upstream build could expose the local MCP server through a public
//! reverse tunnel and a permanent relay URL for Claude/ChatGPT. That is the
//! opposite of what this fork wants: OpenCode connects locally only (same
//! device or USB/adb forwarding), with a bearer token and write approvals.
//!
//! This module keeps the old type names so callers compile, but `start`
//! never opens a socket, never registers anywhere, and always reports the
//! tunnel as off.

#[derive(Clone, Debug, Default)]
pub struct TunnelState {
    pub running: bool,
    pub connecting: bool,
    pub public_url: Option<String>,
    pub error: Option<String>,
    pub permanent_url: Option<String>,
    pub relay_registered: bool,
    pub relay_error: Option<String>,
}

pub struct PublicTunnel;

impl PublicTunnel {
    pub fn start(
        _local_port: u16,
        _relay_url: String,
        _connect_code: String,
        _bearer_token: String,
    ) -> Self {
        PublicTunnel
    }

    pub fn update_relay(&self, _relay_url: String, _connect_code: String, _bearer_token: String) {}

    pub fn snapshot(&self) -> TunnelState {
        TunnelState::default()
    }
}
