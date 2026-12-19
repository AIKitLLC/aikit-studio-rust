//! GET members list and GET one member. Order of checks copies the old route: session first
//! (verifyJWT runs before validation), then path/query validation, then the use case.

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
use crate::http::{error, freshness, params};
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
    let org_id = match params::path_id(&org_id, "orgId") {
        Ok(id) => id,
        Err(issue) => return error::validation(&[issue]),
    };
    let query = match params::list_query(org_id, raw_query.as_deref()) {
        Ok(q) => q,
        Err(issues) => return error::validation(&issues),
    };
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
    let ids = (
        params::path_id(&org_id, "orgId"),
        params::path_id(&member_id, "memberId"),
    );
    let (org_id, member_id) = match ids {
        (Ok(o), Ok(m)) => (o, m),
        (o, m) => {
            let issues: Vec<_> = [o.err(), m.err()].into_iter().flatten().collect();
            return error::validation(&issues);
        }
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
