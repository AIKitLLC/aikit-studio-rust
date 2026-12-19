use laravel::config::Section;

/// The copier and the read model's freshness rule.
///
/// WHY url and key are optional: the API process must start without them (it only reads); the
/// sync commands refuse to run when either is missing.
#[derive(Clone, Section)]
pub struct OrgSync {
    /// Base URL of the organization-read-sync Worker.
    #[env("ORG_SYNC_URL")]
    pub url: Option<String>,
    /// HMAC-SHA256 key shared with that Worker (its SYNC_HMAC_KEY). Never logged.
    #[env("ORG_SYNC_HMAC_KEY")]
    pub hmac_key: Option<String>,
    /// Reads answer 503 when the last finished pull is older than this (ADR-001: 60 s).
    #[env("ORG_READ_MAX_LAG_SECONDS", default = 60)]
    pub max_lag_seconds: i64,
}
