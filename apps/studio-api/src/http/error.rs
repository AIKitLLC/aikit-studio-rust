//! Error bodies, one function per shape the old backend sends.

use laravel::prelude::*;
use organization::domain::errors::ReadError;
use serde_json::json;

use super::auth::AuthFailure;
use super::params::{Issue, NotANumber};

pub fn auth_failure(f: AuthFailure) -> Response {
    let body = match f {
        AuthFailure::NoToken => json!({ "error": "Unauthorized" }),
        AuthFailure::InvalidToken => json!({ "error": "Invalid token" }),
        AuthFailure::BadUserId => json!({
            "success": false,
            "message": "Invalid user ID in authentication token",
            "code": "AUTHENTICATION_ERROR",
        }),
    };
    (StatusCode::UNAUTHORIZED, Json(body)).into_response()
}

/// `handleMemberManagementError`: `{success:false, message, code?}` with the error's status.
pub fn read_error(e: &ReadError) -> Response {
    tagged("[MEMBER-MANAGEMENT-ERROR]", e)
}

/// `handleOrganizationError`: the same body shape, logged under its own tag.
pub fn organization_error(e: &ReadError) -> Response {
    tagged("[ORGANIZATION-ERROR]", e)
}

fn tagged(tag: &str, e: &ReadError) -> Response {
    if matches!(e, ReadError::Store(_) | ReadError::InvalidSettings(_)) {
        eprintln!("{tag} {e}");
    }
    let w = e.wire();
    let mut body = json!({ "success": false, "message": w.message });
    if let Some(code) = w.code {
        body["code"] = json!(code);
    }
    let status = StatusCode::from_u16(w.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    (status, Json(body)).into_response()
}

/// The zod-openapi default hook: 400 `{success:false, error:{issues, name:"ZodError"}}`.
pub fn validation(issues: &[Issue]) -> Response {
    let issues: Vec<_> = issues
        .iter()
        .map(|i| json!({ "code": "invalid_type", "path": [i.path], "message": i.message }))
        .collect();
    let body = json!({ "success": false, "error": { "issues": issues, "name": "ZodError" } });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// zod v4 through the routes' default hook, as the old Worker answers today (2026-12-22):
/// `{success:false, error:{name:"ZodError", message: JSON.stringify(issues, null, 2)}}`.
/// WHY only this issue for now: it is the one the hierarchy routes can raise. The member
/// routes still send the older `{issues}` shape; that gap is its own fix.
pub fn zod_not_a_number(bad: &NotANumber) -> Response {
    let issues = json!([{
        "expected": "number",
        "code": "invalid_type",
        "received": bad.received,
        "path": [bad.path],
        "message": format!("Invalid input: expected number, received {}", bad.received),
    }]);
    let message = serde_json::to_string_pretty(&issues).unwrap_or_default();
    let body = json!({ "success": false, "error": { "name": "ZodError", "message": message } });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}
