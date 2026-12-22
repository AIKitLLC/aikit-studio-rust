//! GetOrgManagementPermissions (7732475). Unlike loadReadable, it passes the requested id, not
//! the row's, to the role lookup: an id with a fraction finds the org (Prisma cuts it) but no
//! role (the lineage query matches the raw value), so it is not found. Measured on the old
//! Worker 2026-12-22: "1.0" answers, "1.9" is 404.

use super::access::{effective_role_with, store_err};
use crate::domain::errors::ReadError;
use crate::domain::lineage::LineageOptions;
use crate::domain::permissions::{self, ManagementPermissions};
use crate::port::OrgReadStore;

pub async fn management_permissions<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    whole: bool,
    user_id: i64,
) -> Result<ManagementPermissions, ReadError> {
    let org = store
        .org_by_id(org_id)
        .await
        .map_err(store_err)?
        .ok_or(ReadError::OrganizationNotFound(org_id))?;
    if let Some(reason) = org.settings_error() {
        return Err(ReadError::InvalidSettings(reason));
    }
    if !whole {
        return Err(ReadError::OrganizationNotFound(org_id));
    }
    let options = LineageOptions {
        allow_inactive_target: true,
        allow_deleted_target: false,
    };
    let role = effective_role_with(store, org_id, user_id, options)
        .await?
        .ok_or(ReadError::OrganizationNotFound(org_id))?;
    Ok(permissions::management_permissions(
        user_id,
        role,
        org.root_owner_id,
    ))
}
