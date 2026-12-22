//! GET /v1/organizations/{id}/management-permissions (7732475): verifyJWT, then
//! `id: z.coerce.number()` (no int check), then GetOrgManagementPermissions.
//! Answer: `{data:{userRole, isRootOwner, permissions:[{action,label,allowed,requiresRootOwner}]}}`.

use axum::http::HeaderMap;
use laravel::config::Section;
use laravel::prelude::*;
use organization::app::permissions;
use organization::domain::errors::ReadError;
use serde_json::{Value, json};

use crate::config::org_sync::OrgSync;
use crate::config::session_auth::SessionAuth;
use crate::http::auth::authenticate;
use crate::http::params::{self, LooseId};
use crate::http::{error, freshness, zod};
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
    let id = match params::loose_id(&raw_id, "id") {
        Ok(id) => id,
        Err(issue) => return zod::response(&[issue]),
    };
    if let Some(stale) = freshness::stale_response(&sync).await {
        return stale;
    }
    let (org_id, whole) = match id {
        LooseId::Id { id, whole } => (id, whole),
        LooseId::PrismaRejects => {
            let e = ReadError::Store(format!("Prisma refuses org id {raw_id:?} (past 2^53 - 1)"));
            return error::organization_error(&e);
        }
    };
    let Some(user_id) = user.user_id else {
        return error::organization_error(&ReadError::OrganizationNotFound(org_id));
    };
    match permissions::management_permissions(&PgReadStore, org_id, whole, user_id).await {
        Ok(p) => {
            let list: Vec<Value> = p
                .permissions
                .iter()
                .map(|x| {
                    json!({
                        "action": x.action,
                        "label": x.label,
                        "allowed": x.allowed,
                        "requiresRootOwner": x.requires_root_owner,
                    })
                })
                .collect();
            Json(json!({ "data": {
                "userRole": p.user_role.as_str(),
                "isRootOwner": p.is_root_owner,
                "permissions": list,
            } }))
            .into_response()
        }
        Err(e) => error::organization_error(&e),
    }
}
