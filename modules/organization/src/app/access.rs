//! `getEffectiveRoleInOrganization` (PrismaMemberQueryService.ts, 7732475): the caller's direct
//! role, or an OWNER/ADMIN role inherited from an active ancestor. `None` means no access.

use std::collections::HashMap;

use crate::domain::errors::ReadError;
use crate::domain::lineage::{self, LineageOptions};
use crate::domain::role::MemberRole;
use crate::port::{OrgReadStore, StoreError};

pub async fn effective_role_in<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    user_id: i64,
) -> Result<Option<MemberRole>, ReadError> {
    effective_role_with(store, org_id, user_id, LineageOptions::default()).await
}

/// The same check with the old code's options (OrgReadAccessService passes
/// `allowInactiveTarget: true`, so a member may still read an inactive org).
pub async fn effective_role_with<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    user_id: i64,
    options: LineageOptions,
) -> Result<Option<MemberRole>, ReadError> {
    let Some(path) = store.org_path(org_id).await.map_err(store_err)? else {
        return Ok(None);
    };
    let nodes = store
        .org_nodes(&lineage::ids_to_load(org_id, &path))
        .await
        .map_err(store_err)?;
    let chain = lineage::walk(org_id, &nodes, options);
    if chain.is_empty() {
        return Ok(None);
    }
    let rows = store
        .active_memberships(&chain, user_id)
        .await
        .map_err(store_err)?;
    let memberships: HashMap<i64, MemberRole> = rows.into_iter().collect();
    Ok(lineage::effective_role(&chain, &memberships))
}

pub(crate) fn store_err(e: StoreError) -> ReadError {
    ReadError::Store(e.0)
}
