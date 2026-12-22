//! The four hierarchy reads of the old organization routes (7732475): ancestors, children,
//! descendants and tree. Each use case calls OrgReadAccessService.loadReadable first: the org
//! must exist and not be deleted, and the caller needs an effective role in it, with the
//! target allowed to be inactive. Anything else is ORG_NOT_FOUND (ORG-HR-04).

use super::access::{effective_role_with, store_err};
use crate::domain::errors::ReadError;
use crate::domain::lineage::LineageOptions;
use crate::domain::org::{self, OrgTree, OrgView};
use crate::port::OrgReadStore;

/// `loadReadable(organizationId, userId, includeDeleted = false)`.
pub async fn load_readable<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    user_id: i64,
) -> Result<OrgView, ReadError> {
    let org = store
        .org_by_id(org_id)
        .await
        .map_err(store_err)?
        .ok_or(ReadError::OrganizationNotFound(org_id))?;
    assert_can_read(store, org, user_id).await
}

/// The rest of loadReadable once the org is found: mapToDto already parsed its settings, then
/// `assertCanRead` wants an effective role, target allowed to be inactive (ORG-HR-04: any
/// failure is not found).
pub async fn assert_can_read<S: OrgReadStore>(
    store: &S,
    org: OrgView,
    user_id: i64,
) -> Result<OrgView, ReadError> {
    checked(std::slice::from_ref(&org))?;
    let options = LineageOptions {
        allow_inactive_target: true,
        allow_deleted_target: false,
    };
    match effective_role_with(store, org.id, user_id, options).await? {
        Some(_) => Ok(org),
        None => Err(ReadError::OrganizationNotFound(org.id)),
    }
}

/// mapToDto runs parseSettings on every row it returns, so one bad row fails the whole read.
pub(crate) fn checked(orgs: &[OrgView]) -> Result<(), ReadError> {
    match orgs.iter().find_map(OrgView::settings_error) {
        Some(reason) => Err(ReadError::InvalidSettings(reason)),
        None => Ok(()),
    }
}

fn all_checked(orgs: Vec<OrgView>) -> Result<Vec<OrgView>, ReadError> {
    checked(&orgs)?;
    Ok(orgs)
}

pub async fn ancestors<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    user_id: i64,
) -> Result<Vec<OrgView>, ReadError> {
    let org = load_readable(store, org_id, user_id).await?;
    let ids = org::ancestor_ids(&org.path);
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let found = store
        .orgs_by_ids_path_order(&ids)
        .await
        .map_err(store_err)?;
    all_checked(found)
}

pub async fn children<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    user_id: i64,
) -> Result<Vec<OrgView>, ReadError> {
    let org = load_readable(store, org_id, user_id).await?;
    all_checked(store.org_children(org.id).await.map_err(store_err)?)
}

pub async fn descendants<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    user_id: i64,
) -> Result<Vec<OrgView>, ReadError> {
    let org = load_readable(store, org_id, user_id).await?;
    all_checked(store.org_descendants(&org.path).await.map_err(store_err)?)
}

pub async fn tree<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    user_id: i64,
) -> Result<OrgTree, ReadError> {
    let org = load_readable(store, org_id, user_id).await?;
    let rest = all_checked(store.org_descendants(&org.path).await.map_err(store_err)?)?;
    Ok(org::build_tree(org, rest))
}
