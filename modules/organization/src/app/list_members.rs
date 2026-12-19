//! `ListOrganizationMembersUseCase` + `getMembers` (7732475).

use super::access::{effective_role_in, store_err};
use crate::domain::errors::ReadError;
use crate::domain::views::MemberPage;
use crate::port::{ListMembersQuery, OrgReadStore};

pub async fn list_members<S: OrgReadStore>(
    store: &S,
    query: &ListMembersQuery,
    requester_id: i64,
) -> Result<MemberPage, ReadError> {
    if effective_role_in(store, query.organization_id, requester_id)
        .await?
        .is_none()
    {
        // ORG-HR-04: no role here looks exactly like a missing org.
        return Err(ReadError::OrganizationNotFound(query.organization_id));
    }
    let (data, total) = store.list_members(query).await.map_err(store_err)?;
    Ok(MemberPage {
        data,
        total,
        page: query.page,
        limit: query.limit,
        total_pages: total.div_ceil(query.limit),
    })
}
