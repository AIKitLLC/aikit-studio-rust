//! GET members list and GET one member. Order of checks copies the old route: session first
//! (verifyJWT runs before validation), then the query, then the path (the Worker answers 400 on
//! a bad query before it reads the path, measured 2026-12-22), then the use case.

use axum::extract::RawQuery;
use axum::http::HeaderMap;
use laravel::config::Section;
use laravel::prelude::*;
use organization::app;
use organization::domain::errors::ReadError;

use crate::config::org_sync::OrgSync;
use crate::config::session_auth::SessionAuth;
use crate::http::auth::authenticate;
use crate::http::wire::{Envelope, MemberWire, PageWire};
use crate::http::{error, freshness, params, zod};
use crate::platform::PgReadStore;

pub async fn index(
    Params(org_id): Params<String>,
    RawQuery(raw_query): RawQuery,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    let user = match authenticate(&headers, auth.jwt_secret.as_bytes()) {
        Ok(user) => user,
        Err(f) => return error::auth_failure(f),
    };
    let filter = match params::list_query(raw_query.as_deref()) {
        Ok(f) => f,
        Err(issues) => return zod::response(&issues),
    };
    let org_id = match params::path_id(&org_id, "orgId") {
        Ok(id) => id,
        Err(issues) => return zod::response(&issues),
    };
    let query = filter.for_org(org_id);
    if let Some(stale) = freshness::stale_response(&sync).await {
        return stale;
    }
    let Some(user_id) = user.user_id else {
        return error::read_error(&ReadError::OrganizationNotFound(org_id));
    };
    match app::list_members(&PgReadStore, &query, user_id).await {
        Ok(page) => Json(Envelope {
            data: PageWire::from(&page),
        })
        .into_response(),
        Err(e) => error::read_error(&e),
    }
}

pub async fn show(
    Params((org_id, member_id)): Params<(String, String)>,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    let user = match authenticate(&headers, auth.jwt_secret.as_bytes()) {
        Ok(user) => user,
        Err(f) => return error::auth_failure(f),
    };
    let (org_id, member_id) = match params::path_ids((&org_id, "orgId"), (&member_id, "memberId")) {
        Ok(ids) => ids,
        Err(issues) => return zod::response(&issues),
    };
    if let Some(stale) = freshness::stale_response(&sync).await {
        return stale;
    }
    let Some(user_id) = user.user_id else {
        return error::read_error(&ReadError::OrganizationNotFound(org_id));
    };
    match app::get_member(&PgReadStore, org_id, member_id, user_id).await {
        Ok(member) => Json(MemberWire::from(&member)).into_response(),
        Err(e) => error::read_error(&e),
    }
}
