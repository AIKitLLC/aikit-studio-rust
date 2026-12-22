//! GET /v1/organizations/check-slug and /v1/organizations/slug/{slug} (7732475). Order copies
//! the old routes: verifyJWT, then the zod check, then the use case, whose errors go through
//! handleOrganizationError.

use axum::extract::RawQuery;
use axum::http::HeaderMap;
use laravel::config::Section;
use laravel::prelude::*;
use organization::app::slug::{self, SlugCheck};
use organization::domain::errors::ReadError;
use serde_json::json;

use crate::config::org_sync::OrgSync;
use crate::config::session_auth::SessionAuth;
use crate::http::auth::authenticate;
use crate::http::wire::{Envelope, OrgWire};
use crate::http::{error, freshness, params, zod};
use crate::platform::PgReadStore;

/// `{data:{available:true}}`, or `available:false` with the old reason. The caller is not used,
/// so a token with a non-integer userId still gets an answer here, as in the old route.
pub async fn check(
    RawQuery(raw_query): RawQuery,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    if let Err(f) = authenticate(&headers, auth.jwt_secret.as_bytes()) {
        return error::auth_failure(f);
    }
    let slug = match params::slug_query(raw_query.as_deref()) {
        Ok(s) => s,
        Err(issue) => return zod::response(&[issue]),
    };
    if let Some(stale) = freshness::stale_response(&sync).await {
        return stale;
    }
    match slug::check_slug(&PgReadStore, &slug).await {
        Ok(SlugCheck { available: true }) => {
            Json(json!({ "data": { "available": true } })).into_response()
        }
        Ok(SlugCheck { available: false }) => Json(json!({
            "data": { "available": false, "reason": SlugCheck::TAKEN }
        }))
        .into_response(),
        Err(e) => error::organization_error(&e),
    }
}

/// `{data: Organization}` when the caller may read it; the path's `z.string()` takes any text.
pub async fn show(
    Params(slug): Params<String>,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    let user = match authenticate(&headers, auth.jwt_secret.as_bytes()) {
        Ok(user) => user,
        Err(f) => return error::auth_failure(f),
    };
    if let Some(stale) = freshness::stale_response(&sync).await {
        return stale;
    }
    let Some(user_id) = user.user_id else {
        return error::organization_error(&ReadError::SlugNotFound(slug));
    };
    match slug::by_slug(&PgReadStore, &slug, user_id).await {
        Ok(org) => match OrgWire::new(&org) {
            Some(data) => Json(Envelope { data }).into_response(),
            None => error::organization_error(&ReadError::InvalidSettings("settings".into())),
        },
        Err(e) => error::organization_error(&e),
    }
}
