//! Error bodies, one function per shape the old backend sends.

use laravel::prelude::*;
use organization::domain::errors::ReadError;
use serde_json::json;

use super::auth::AuthFailure;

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
