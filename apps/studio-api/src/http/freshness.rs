//! The ADR-001 lag rule on reads: past MAX_COPY_LAG the read model may still hold a member who
//! was removed on D1, so reads answer 503 instead (new behavior; the old backend reads D1).

use laravel::prelude::*;
use organization::sync::lag::is_fresh;
use serde_json::json;

use crate::config::org_sync::OrgSync;
use crate::platform::{clock::now_ms, last_pull_done_ms};

/// `None` when reads may go on, else the 503 to send.
pub async fn stale_response(cfg: &OrgSync) -> Option<Response> {
    let done = match last_pull_done_ms().await {
        Ok(done) => done,
        Err(e) => {
            eprintln!("[ORG-READ] lag check failed: {e}");
            None
        }
    };
    if is_fresh(done, now_ms(), cfg.max_lag_seconds.saturating_mul(1000)) {
        return None;
    }
    let body = json!({ "success": false, "message": "Service temporarily unavailable", "code": "READ_MODEL_STALE" });
    Some(
        (
            StatusCode::SERVICE_UNAVAILABLE,
            [("retry-after", "15")],
            Json(body),
        )
            .into_response(),
    )
}
