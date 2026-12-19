//! Error bodies, one function per shape the old backend sends.

use laravel::prelude::*;
use organization::domain::errors::ReadError;
use serde_json::json;

use super::auth::AuthFailure;
use super::params::Issue;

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
    if let ReadError::Store(detail) = e {
        eprintln!("[MEMBER-MANAGEMENT-ERROR] store: {detail}");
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
