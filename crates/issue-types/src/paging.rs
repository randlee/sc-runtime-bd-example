use std::fmt;

use crate::MAX_PAGE_SIZE;

/// An issue page size is outside the supported range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidPageLimit;

impl fmt::Display for InvalidPageLimit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "page limit must be between 1 and {MAX_PAGE_SIZE}"
        )
    }
}

impl std::error::Error for InvalidPageLimit {}

/// Checks the page-size limit shared by the CLI and HTTP/MCP handlers.
pub fn validate_page_limit(limit: u16) -> Result<u16, InvalidPageLimit> {
    if (1..=MAX_PAGE_SIZE).contains(&limit) {
        Ok(limit)
    } else {
        Err(InvalidPageLimit)
    }
}

#[cfg(feature = "cli")]
pub(crate) fn parse_page_limit(raw: &str) -> Result<u16, InvalidPageLimit> {
    validate_page_limit(raw.parse().map_err(|_| InvalidPageLimit)?)
}
