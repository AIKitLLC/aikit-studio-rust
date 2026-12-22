//! GET /v1/organizations/{id}/ancestors, /children, /descendants and /tree (7732475).
//! The param keeps the name `org_id`: the router needs one name per path segment, and the
//! members routes already named it.
//! Order copies the old route: verifyJWT, then the `z.coerce.number()` param, then the use
//! case, whose errors go through handleOrganizationError. Every answer is `{data: ...}`.

use axum::http::HeaderMap;
use laravel::config::Section;
use laravel::prelude::*;
use organization::app::hierarchy;
use organization::domain::errors::ReadError;
use organization::domain::org::OrgView;

use crate::config::org_sync::OrgSync;
use crate::config::session_auth::SessionAuth;
use crate::http::auth::authenticate;
use crate::http::params::{self, LooseId};
use crate::http::wire::{Envelope, OrgWire, TreeWire};
use crate::http::{error, freshness, zod};
use crate::platform::PgReadStore;

/// Session, param and lag checks shared by the four reads: `(org_id, user_id)` or the answer.
async fn guard(
    raw_id: &str,
    headers: &HeaderMap,
    auth: &SessionAuth,
    sync: &OrgSync,
) -> Result<(i64, i64), Response> {
    let user = authenticate(headers, auth.jwt_secret.as_bytes()).map_err(error::auth_failure)?;
    let id = params::loose_id(raw_id, "id").map_err(|i| zod::response(&[i]))?;
    if let Some(stale) = freshness::stale_response(sync).await {
        return Err(stale);
    }
    let org_id = match id {
        // loadReadable checks the role on the row's own id, so a fraction reads like its whole part.
        LooseId::Id { id, .. } => id,
        LooseId::PrismaRejects => {
            let e = ReadError::Store(format!("Prisma refuses org id {raw_id:?} (past 2^53 - 1)"));
            return Err(error::organization_error(&e));
        }
    };
    let user_id = user
        .user_id
        .ok_or_else(|| error::organization_error(&ReadError::OrganizationNotFound(org_id)))?;
    Ok((org_id, user_id))
}

fn list(result: Result<Vec<OrgView>, ReadError>) -> Response {
    let orgs = match result {
        Ok(orgs) => orgs,
        Err(e) => return error::organization_error(&e),
    };
    match orgs.iter().map(OrgWire::new).collect::<Option<Vec<_>>>() {
        Some(data) => Json(Envelope { data }).into_response(),
        None => bad_settings(),
    }
}

/// Unreachable after the use case's own check; kept so a bad row never panics.
fn bad_settings() -> Response {
    error::organization_error(&ReadError::InvalidSettings("settings are not JSON".into()))
}

pub async fn ancestors(
    Params(id): Params<String>,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    match guard(&id, &headers, &auth, &sync).await {
        Ok((org, user)) => list(hierarchy::ancestors(&PgReadStore, org, user).await),
        Err(r) => r,
    }
}

pub async fn children(
    Params(id): Params<String>,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    match guard(&id, &headers, &auth, &sync).await {
        Ok((org, user)) => list(hierarchy::children(&PgReadStore, org, user).await),
        Err(r) => r,
    }
}

pub async fn descendants(
    Params(id): Params<String>,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    match guard(&id, &headers, &auth, &sync).await {
        Ok((org, user)) => list(hierarchy::descendants(&PgReadStore, org, user).await),
        Err(r) => r,
    }
}

pub async fn tree(
    Params(id): Params<String>,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    let (org, user) = match guard(&id, &headers, &auth, &sync).await {
        Ok(ids) => ids,
        Err(r) => return r,
    };
    match hierarchy::tree(&PgReadStore, org, user).await {
        Ok(t) => match TreeWire::new(&t) {
            Some(data) => Json(Envelope { data }).into_response(),
            None => bad_settings(),
        },
        Err(e) => error::organization_error(&e),
    }
}
