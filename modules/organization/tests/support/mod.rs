//! In-memory `OrgReadStore` for the use-case tests. Mirrors the SQL adapter's filters.

use organization::domain::lineage::OrgNode;
use organization::domain::role::MemberRole;
use organization::domain::views::{MemberView, UserView};
use organization::port::{ListMembersQuery, OrgReadStore, StoreError};

#[derive(Default)]
pub struct MemoryStore {
    pub orgs: Vec<(OrgNode, String)>,
    pub members: Vec<MemberView>,
}

impl MemoryStore {
    pub fn org(&mut self, id: i64, parent: Option<i64>, path: &str) -> &mut Self {
        let node = OrgNode {
            id,
            parent_id: parent,
            status: "Active".into(),
            is_deleted: 0,
            kind: "TEAM".into(),
        };
        self.orgs.push((node, path.into()));
        self
    }

    pub fn member(&mut self, id: i64, org: i64, user: i64, role: &str) -> &mut Self {
        self.members.push(MemberView {
            id,
            organization_id: org,
            user_id: user,
            role: role.into(),
            is_root_owner: false,
            joined_at: format!("2026-12-01T00:00:{:02}.000Z", id % 60),
            deleted_at: None,
            created_at: format!("2026-12-01T00:00:{:02}.000Z", id % 60),
            updated_at: "2026-12-01T00:00:00.000Z".into(),
            user: UserView {
                id: user,
                email: format!("u{user}@example.test"),
                user_name: format!("User{user}"),
            },
        });
        self
    }
}

impl OrgReadStore for MemoryStore {
    async fn org_path(&self, org_id: i64) -> Result<Option<String>, StoreError> {
        Ok(self
            .orgs
            .iter()
            .find(|(n, _)| n.id == org_id)
            .map(|(_, p)| p.clone()))
    }

    async fn org_nodes(&self, ids: &[i64]) -> Result<Vec<OrgNode>, StoreError> {
        Ok(self
            .orgs
            .iter()
            .filter(|(n, _)| ids.contains(&n.id))
            .map(|(n, _)| n.clone())
            .collect())
    }

    async fn active_memberships(
        &self,
        org_ids: &[i64],
        user_id: i64,
    ) -> Result<Vec<(i64, MemberRole)>, StoreError> {
        Ok(self
            .members
            .iter()
            .filter(|m| {
                org_ids.contains(&m.organization_id)
                    && m.user_id == user_id
                    && m.deleted_at.is_none()
            })
            .filter_map(|m| MemberRole::parse(&m.role).map(|r| (m.organization_id, r)))
            .collect())
    }

    async fn list_members(
        &self,
        q: &ListMembersQuery,
    ) -> Result<(Vec<MemberView>, u64), StoreError> {
        let matching: Vec<MemberView> = self
            .members
            .iter()
            .filter(|m| m.organization_id == q.organization_id && m.deleted_at.is_none())
            .filter(|m| q.role.is_none_or(|r| m.role == r.as_str()))
            .filter(|m| {
                q.search
                    .as_deref()
                    .is_none_or(|s| m.user.user_name.contains(s) || m.user.email.contains(s))
            })
            .cloned()
            .collect();
        let total = matching.len() as u64;
        let skip = ((q.page - 1) * q.limit) as usize;
        Ok((
            matching
                .into_iter()
                .skip(skip)
                .take(q.limit as usize)
                .collect(),
            total,
        ))
    }

    async fn member_by_id(&self, member_id: i64) -> Result<Option<MemberView>, StoreError> {
        Ok(self
            .members
            .iter()
            .find(|m| m.id == member_id && m.deleted_at.is_none())
            .cloned())
    }
}
