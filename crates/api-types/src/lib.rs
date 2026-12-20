//! API contracts and error presentation shared by the CLI and daemon.

use std::fmt;

pub mod issues;

/// Encodes a request validation failure with the common input error code.
pub fn input_error(cause: &str) -> sc_command::OpError {
    sc_command::OpError::from_code(
        sc_command::ErrorKind::InvalidInput,
        sc_command::CODE_INPUT_INVALID,
        cause,
    )
}

/// Formats a stable code, cause, and recovery for an agent-facing error.
#[must_use]
pub fn agent_line(code: &str, cause: impl fmt::Display, recovery: &str) -> String {
    format!("{code} {cause} — {recovery}")
}
