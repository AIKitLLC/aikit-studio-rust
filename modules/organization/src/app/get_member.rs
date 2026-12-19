//! `GetMemberByIdUseCase` (7732475): access first, then the member, then that it belongs to
//! the org in the path. A member of another org reads as not found, never as forbidden.

use super::access::{effective_role_in, store_err};
use crate::domain::errors::ReadError;
use crate::domain::views::MemberView;
use crate::port::OrgReadStore;

pub async fn get_member<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    member_id: i64,
    requester_id: i64,
) -> Result<MemberView, ReadError> {
    if effective_role_in(store, org_id, requester_id)
        .await?
        .is_none()
    {
        return Err(ReadError::OrganizationNotFound(org_id));
    }
    let member = store
        .member_by_id(member_id)
        .await
        .map_err(store_err)?
        .ok_or(ReadError::MemberNotFound)?;
    if member.organization_id != org_id {
        return Err(ReadError::MemberNotFound);
    }
    Ok(member)
}
