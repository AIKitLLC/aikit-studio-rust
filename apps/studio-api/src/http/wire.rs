//! JSON shapes the old backend sends. Field order follows `toMemberWithUserDto`
//! (PrismaMemberQueryService.ts). The old route does not strip fields its OpenAPI schema leaves
//! out (isActive, deletedAt, createdAt, updatedAt), so clients may read them: we send them too.

use organization::domain::views::{MemberPage, MemberView};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserWire<'a> {
    pub id: i64,
    pub email: &'a str,
    pub user_name: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberWire<'a> {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    pub role: &'a str,
    pub is_root_owner: bool,
    pub joined_at: &'a str,
    pub is_active: bool,
    pub deleted_at: Option<&'a str>,
    pub created_at: &'a str,
    pub updated_at: &'a str,
    pub user: UserWire<'a>,
}

impl<'a> From<&'a MemberView> for MemberWire<'a> {
    fn from(m: &'a MemberView) -> Self {
        Self {
            id: m.id,
            organization_id: m.organization_id,
            user_id: m.user_id,
            role: &m.role,
            is_root_owner: m.is_root_owner,
            joined_at: &m.joined_at,
            is_active: m.deleted_at.is_none(),
            deleted_at: m.deleted_at.as_deref(),
            created_at: &m.created_at,
            updated_at: &m.updated_at,
            user: UserWire {
                id: m.user.id,
                email: &m.user.email,
                user_name: &m.user.user_name,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageWire<'a> {
    pub data: Vec<MemberWire<'a>>,
    pub total: u64,
    pub page: u64,
    pub limit: u64,
    pub total_pages: u64,
}

/// The list route wraps the page once more: `{"data": {"data": [...], "total": ...}}`.
#[derive(Serialize)]
pub struct Envelope<T> {
    pub data: T,
}

impl<'a> From<&'a MemberPage> for PageWire<'a> {
    fn from(p: &'a MemberPage) -> Self {
        Self {
            data: p.data.iter().map(MemberWire::from).collect(),
            total: p.total,
            page: p.page,
            limit: p.limit,
            total_pages: p.total_pages,
        }
    }
}
