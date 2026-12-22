//! GET /v1/organizations (list-organizations.handler.ts, 7732475): verifyJWT, then the zod
//! query, then ListOrganizations scoped to the caller.
//!
//! The answer is NOT wrapped in `data` twice: the old handler returns the paginated result
//! as is, `{data:[Organization], total, page, limit, totalPages}`. `page`, `limit` and
//! `totalPages` are JavaScript numbers (1.5, -6, 1000000000000000), written as JS writes them.

use axum::extract::RawQuery;
use axum::http::{HeaderMap, header};
use laravel::config::Section;
use laravel::prelude::*;
use organization::app::list_orgs::{OrgPage, list_orgs};
use organization::domain::errors::ReadError;

use crate::config::org_sync::OrgSync;
use crate::config::session_auth::SessionAuth;
use crate::http::auth::authenticate;
use crate::http::js_number::js_to_string;
use crate::http::org_list_query::org_list_query;
use crate::http::wire::OrgWire;
use crate::http::{error, freshness, zod};
use crate::platform::PgReadStore;

pub async fn index(
    RawQuery(raw_query): RawQuery,
    headers: HeaderMap,
    auth: Section<SessionAuth>,
    sync: Section<OrgSync>,
) -> Response {
    let user = match authenticate(&headers, auth.jwt_secret.as_bytes()) {
        Ok(user) => user,
        Err(f) => return error::auth_failure(f),
    };
    let query = match org_list_query(raw_query.as_deref()) {
        Ok(q) => q,
        Err(issues) => return zod::response(&issues),
    };
    if let Some(stale) = freshness::stale_response(&sync).await {
        return stale;
    }
    match list_orgs(&PgReadStore, user.user_id, &query).await {
        Ok(page) => body(&page),
        Err(e) => error::organization_error(&e),
    }
}

fn body(page: &OrgPage) -> Response {
    let Some(orgs) = page
        .orgs
        .iter()
        .map(OrgWire::new)
        .collect::<Option<Vec<_>>>()
    else {
        // The use case already refused a page with unparsable settings.
        return error::organization_error(&ReadError::Store("settings".into()));
    };
    let data = match serde_json::to_string(&orgs) {
        Ok(d) => d,
        Err(e) => return error::organization_error(&ReadError::Store(e.to_string())),
    };
    let p = &page.paging;
    let text = format!(
        r#"{{"data":{data},"total":{},"page":{},"limit":{},"totalPages":{}}}"#,
        page.total,
        js_to_string(p.page),
        js_to_string(p.limit),
        js_to_string(p.total_pages(page.total)),
    );
    ([(header::CONTENT_TYPE, "application/json")], text).into_response()
}
