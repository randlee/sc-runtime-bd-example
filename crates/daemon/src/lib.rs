//! HTTP adapters for the Beads issue service.
//!
//! `/health` is mounted by sc-runtime and reports process liveness. It does
//! not check the SQLite issue database. `GET /ready` probes the configured stores.

#[cfg(feature = "mcp")]
pub mod mcp;
#[cfg(feature = "mcp")]
use mcp::WidgetServer as Server;
#[cfg(not(feature = "mcp"))]
type Server = ();

/// Whether this build registers MCP tools.
pub const MCP_ENABLED: bool = cfg!(feature = "mcp");
pub mod agent_error;
pub mod composition;
pub use composition::{endpoint, start};
pub mod observability;
pub mod ops;
pub mod routes;
/// Embedded MCP App View, present only when the presentation is enabled.
#[cfg(feature = "mcp-app")]
pub mod view {
    include!("view.rs");
}

use std::path::PathBuf;

use sc_runtime::DaemonConfig;
use sc_transport::{AppName, TransportError};
use serde::Deserialize;

/// Generated application name. cargo-generate fills this from `--name`.
pub const APP_NAME: &str = "bd-example";

/// Resolves the instance root from configuration or the transport default.
///
/// This does not invent an endpoint or a TCP port.
///
/// # Errors
///
/// Returns the transport error when the instance root cannot be resolved.
pub fn instance_root(config: &AppConfig, app: &AppName) -> Result<PathBuf, TransportError> {
    if let Some(root) = &config.daemon.transport.instance_root {
        return Ok(root.clone());
    }
    sc_transport::instance_root(app)
}

include!("open/sqlite/sqlite.rs");
