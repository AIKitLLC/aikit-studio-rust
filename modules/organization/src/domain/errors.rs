//! The errors a member read can end with, and the one table that maps them to the wire.
//! Codes and messages come from lumilink-be `shared/error-codes.ts`, `Organization.error.ts`,
//! `Member.error.ts` and `member-management.error-handler.ts` (7732475): the handler sends the
//! error's `userMessage`, not its internal message.

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReadError {
    /// Unknown org, inactive org or ancestor chain, or a caller with no role here.
    /// One error for all of them is ORG-HR-04: the answer never says which one it was.
    #[error("Organization {0} not found")]
    OrganizationNotFound(i64),
    /// The same answer as `OrganizationNotFound`, for a lookup by slug.
    #[error("Organization with slug {0:?} not found")]
    SlugNotFound(String),
    #[error("Member not found")]
    MemberNotFound,
    /// InvalidSettingsError: a stored settings value is not JSON (400 in the old routes).
    #[error("Invalid organization settings: Failed to parse organization settings: {0}")]
    InvalidSettings(String),
    #[error("storage failed: {0}")]
    Store(String),
}

/// What the HTTP adapter sends for an error: status, `code` (absent for a 500) and message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WireError {
    pub status: u16,
    pub code: Option<&'static str>,
    pub message: &'static str,
}

impl ReadError {
    pub fn wire(&self) -> WireError {
        match self {
            Self::OrganizationNotFound(_) | Self::SlugNotFound(_) => WireError {
                status: 404,
                code: Some("ORG_NOT_FOUND"),
                message: "Organization not found",
            },
            Self::MemberNotFound => WireError {
                status: 404,
                code: Some("MEMBER_NOT_FOUND"),
                message: "Member not found in this organization",
            },
            // The old message ends with V8's JSON.parse text, which no other parser can copy.
            Self::InvalidSettings(_) => WireError {
                status: 400,
                code: Some("ORG_INVALID_SETTINGS"),
                message: "Invalid organization settings: Failed to parse organization settings",
            },
            Self::Store(_) => WireError {
                status: 500,
                code: None,
                message: "Internal server error",
            },
        }
    }
}
