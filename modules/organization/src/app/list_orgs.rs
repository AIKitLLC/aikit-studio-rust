//! ListOrganizations (lumilink-be 7732475): `getOrganizations` with the caller's id, so only
//! the scoped branch exists here. An org is listed when the user can reach it
//! (findAccessibleUserOrgRoles) or holds a live membership in it, AGENT and SYSTEM orgs never.

use super::access::store_err;
use super::hierarchy::checked;
use crate::domain::accessible::{admin_paths, resolve};
use crate::domain::errors::ReadError;
use crate::domain::org::OrgView;
use crate::domain::org_list::{OrgListQuery, Paging, parent_filter, search_pattern};
use crate::port::{OrgListScope, OrgReadStore};

/// One page, with the paging the answer echoes.
#[derive(Debug, Clone, PartialEq)]
pub struct OrgPage {
    pub orgs: Vec<OrgView>,
    pub total: u64,
    pub paging: Paging,
}

/// `user_id` is `None` for a claim that is not a whole number: no org matches it here (the
/// old backend truncates it instead; a known gap, see auth.rs).
pub async fn list_orgs<S: OrgReadStore>(
    store: &S,
    user_id: Option<i64>,
    query: &OrgListQuery,
) -> Result<OrgPage, ReadError> {
    // D1 refuses a LIMIT or OFFSET that is not a whole i64, and the old route answers 500.
    let paging = Paging::new(query.page, query.limit)
        .map_err(|_| ReadError::Store("LIMIT or OFFSET is not a whole i64".into()))?;
    let Some(user_id) = user_id else {
        return Ok(OrgPage {
            orgs: Vec::new(),
            total: 0,
            paging,
        });
    };
    let direct = store.direct_roles(user_id).await.map_err(store_err)?;
    let paths = admin_paths(&direct);
    let descendants = if paths.is_empty() {
        Vec::new()
    } else {
        store.descendant_nodes(&paths).await.map_err(store_err)?
    };
    let mut accessible: Vec<i64> = resolve(&direct, &descendants).into_keys().collect();
    accessible.sort_unstable();
    let scope = OrgListScope {
        user_id,
        accessible,
        status: query.status,
        search: query.search.as_deref().map(search_pattern),
        parent: parent_filter(query.parent_id),
        root_only: query.root_only,
        include_deleted: query.include_deleted,
        limit: paging.sql_limit,
        offset: paging.sql_offset,
    };
    let (orgs, total) = store.list_orgs(&scope).await.map_err(store_err)?;
    // mapToDto parses every row's settings; one bad row fails the page.
    checked(&orgs)?;
    Ok(OrgPage {
        orgs,
        total,
        paging,
    })
}
