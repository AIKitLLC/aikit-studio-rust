//! GET /v1/organizations/{id}/locale-defaults (org-locale-defaults.schemas.ts, 7732475):
//! verifyJWT, then `id: z.coerce.number().int().positive()`, then GetOrgLocaleDefaults.
//! Answer: `{data:{locale, timeZone}}`, each null when not set or no longer valid.

use axum::http::HeaderMap;
use laravel::config::Section;
use laravel::prelude::*;
use organization::app::locale;
use organization::domain::errors::ReadError;
use serde_json::json;

use crate::config::org_sync::OrgSync;
use crate::config::session_auth::SessionAuth;
use crate::http::auth::authenticate;
use crate::http::{error, freshness, params, zod};
use crate::platform::PgReadStore;

pub async fn show(
    Params(raw_id): Params<String>,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    let user = match authenticate(&headers, auth.jwt_secret.as_bytes()) {
        Ok(user) => user,
        Err(f) => return error::auth_failure(f),
    };
    let org_id = match params::path_id(&raw_id, "id") {
        Ok(id) => id,
        Err(issues) => return zod::response(&issues),
    };
    if let Some(stale) = freshness::stale_response(&sync).await {
        return stale;
    }
    let Some(user_id) = user.user_id else {
        return error::organization_error(&ReadError::OrganizationNotFound(org_id));
    };
    match locale::locale_defaults(&PgReadStore, org_id, user_id).await {
        Ok(d) => {
            Json(json!({ "data": { "locale": d.locale, "timeZone": d.time_zone } })).into_response()
        }
        Err(e) => error::organization_error(&e),
    }
}
