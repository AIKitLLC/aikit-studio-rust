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

/// OrganizationResponseDto as `PrismaOrganizationQueryService.mapToDto` builds it (7732475):
/// settings merged with defaults, depth from the path, businessActivities always empty.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgWire<'a> {
    pub id: i64,
    pub public_id: &'a str,
    pub name: &'a str,
    pub slug: &'a str,
    pub root_owner_id: i64,
    pub parent_id: Option<i64>,
    pub path: &'a str,
    pub depth: usize,
    pub status: &'a str,
    pub settings: serde_json::Value,
    pub is_deleted: bool,
    pub deleted_at: Option<&'a str>,
    pub created_at: &'a str,
    pub updated_at: &'a str,
    pub business_activities: [(); 0],
}

impl<'a> OrgWire<'a> {
    /// `None` when the stored settings are not JSON (the old code throws there).
    pub fn new(o: &'a organization::domain::org::OrgView) -> Option<Self> {
        Some(Self {
            id: o.id,
            public_id: &o.public_id,
            name: &o.name,
            slug: &o.slug,
            root_owner_id: o.root_owner_id,
            parent_id: o.parent_id,
            path: &o.path,
            depth: o.depth(),
            status: &o.status,
            settings: crate::http::org_settings::shape(o.settings.as_deref())?,
            is_deleted: o.is_deleted,
            deleted_at: o.deleted_at.as_deref(),
            created_at: &o.created_at,
            updated_at: &o.updated_at,
            business_activities: [],
        })
    }
}

/// OrganizationHierarchyDto: the org's fields, then `children`.
#[derive(Serialize)]
pub struct TreeWire<'a> {
    #[serde(flatten)]
    pub org: OrgWire<'a>,
    pub children: Vec<TreeWire<'a>>,
}

impl<'a> TreeWire<'a> {
    pub fn new(t: &'a organization::domain::org::OrgTree) -> Option<Self> {
        Some(Self {
            org: OrgWire::new(&t.org)?,
            children: t
                .children
                .iter()
                .map(TreeWire::new)
                .collect::<Option<_>>()?,
        })
    }
}
