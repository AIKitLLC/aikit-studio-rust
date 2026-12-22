//! In-memory `OrgReadStore` for the use-case tests. Mirrors the SQL adapter's filters.
// Each test binary uses a different part of this shared store.
#![allow(dead_code)]

use std::collections::HashMap;

use organization::domain::accessible::{DescendantNode, DirectRole};
use organization::domain::lineage::OrgNode;
use organization::domain::org::OrgView;
use organization::domain::role::MemberRole;
use organization::domain::views::{MemberView, UserView};
use organization::port::{ListMembersQuery, OrgListScope, OrgReadStore, StoreError, StoredLocale};

#[derive(Default)]
pub struct MemoryStore {
    pub orgs: Vec<(OrgNode, String)>,
    pub members: Vec<MemberView>,
    pub names: HashMap<i64, String>,
    pub settings: HashMap<i64, String>,
    pub locales: HashMap<i64, (Option<String>, Option<String>)>,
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

    pub fn named(&mut self, id: i64, name: &str) -> &mut Self {
        self.names.insert(id, name.into());
        self
    }

    pub fn settings(&mut self, id: i64, raw: &str) -> &mut Self {
        self.settings.insert(id, raw.into());
        self
    }

    pub fn set(&mut self, id: i64, status: &str, deleted: bool) -> &mut Self {
        for (n, _) in self.orgs.iter_mut().filter(|(n, _)| n.id == id) {
            n.status = status.into();
            n.is_deleted = i64::from(deleted);
        }
        self
    }

    pub fn kind(&mut self, id: i64, kind: &str) -> &mut Self {
        for (n, _) in self.orgs.iter_mut().filter(|(n, _)| n.id == id) {
            n.kind = kind.into();
        }
        self
    }

    fn view(&self, n: &OrgNode, path: &str) -> OrgView {
        OrgView {
            id: n.id,
            public_id: format!("pub-{}", n.id),
            name: self
                .names
                .get(&n.id)
                .cloned()
                .unwrap_or(format!("org{}", n.id)),
            slug: format!("org-{}", n.id),
            root_owner_id: 1,
            parent_id: n.parent_id,
            path: path.into(),
            status: n.status.clone(),
            settings: self.settings.get(&n.id).cloned(),
            is_deleted: n.is_deleted != 0,
            deleted_at: None,
            created_at: "2026-12-01T00:00:00.000Z".into(),
            updated_at: "2026-12-01T00:00:00.000Z".into(),
        }
    }

    fn live(&self) -> impl Iterator<Item = OrgView> + '_ {
        self.orgs
            .iter()
            .filter(|(n, _)| n.is_deleted == 0)
            .map(|(n, p)| self.view(n, p))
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

    async fn org_by_id(&self, org_id: i64) -> Result<Option<OrgView>, StoreError> {
        Ok(self.live().find(|o| o.id == org_id))
    }

    async fn org_by_slug(&self, slug: &str) -> Result<Option<OrgView>, StoreError> {
        Ok(self.live().find(|o| o.slug == slug))
    }

    async fn slug_taken(&self, slug: &str) -> Result<bool, StoreError> {
        Ok(self.live().any(|o| o.slug == slug))
    }

    async fn org_locale_defaults(&self, org_id: i64) -> Result<Option<StoredLocale>, StoreError> {
        let live = self.live().any(|o| o.id == org_id);
        Ok(live.then(|| self.locales.get(&org_id).cloned().unwrap_or((None, None))))
    }

    async fn orgs_by_ids_path_order(&self, ids: &[i64]) -> Result<Vec<OrgView>, StoreError> {
        let mut v: Vec<OrgView> = self.live().filter(|o| ids.contains(&o.id)).collect();
        v.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
        Ok(v)
    }

    async fn org_children(&self, parent_id: i64) -> Result<Vec<OrgView>, StoreError> {
        let mut v: Vec<OrgView> = self
            .live()
            .filter(|o| o.parent_id == Some(parent_id))
            .collect();
        v.sort_by(|a, b| {
            a.name
                .as_bytes()
                .cmp(b.name.as_bytes())
                .then(a.id.cmp(&b.id))
        });
        Ok(v)
    }

    async fn org_descendants(&self, path: &str) -> Result<Vec<OrgView>, StoreError> {
        let prefix = format!("{path}/");
        let mut v: Vec<OrgView> = self
            .live()
            .filter(|o| o.path.starts_with(&prefix))
            .collect();
        v.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
        Ok(v)
    }

    async fn direct_roles(&self, user_id: i64) -> Result<Vec<DirectRole>, StoreError> {
        Ok(self
            .members
            .iter()
            .filter(|m| m.user_id == user_id && m.deleted_at.is_none())
            .filter_map(|m| {
                let (n, path) = self.orgs.iter().find(|(n, _)| n.id == m.organization_id)?;
                let usable = n.is_deleted == 0 && n.status == "Active" && n.kind != "SYSTEM";
                Some(DirectRole {
                    organization_id: n.id,
                    role: MemberRole::parse(&m.role).filter(|_| usable)?,
                    parent_id: n.parent_id,
                    path: path.clone(),
                })
            })
            .collect())
    }

    async fn descendant_nodes(&self, paths: &[String]) -> Result<Vec<DescendantNode>, StoreError> {
        Ok(self
            .orgs
            .iter()
            .filter(|(n, p)| {
                n.kind != "SYSTEM" && paths.iter().any(|a| p.starts_with(&format!("{a}/")))
            })
            .map(|(n, _)| DescendantNode {
                id: n.id,
                parent_id: n.parent_id,
                status: n.status.clone(),
                is_deleted: n.is_deleted,
            })
            .collect())
    }

    /// Same createdAt for every org here, so the order is id ascending; search unsupported.
    async fn list_orgs(&self, s: &OrgListScope) -> Result<(Vec<OrgView>, u64), StoreError> {
        let member = |id: i64| {
            self.members.iter().any(|m| {
                m.organization_id == id && m.user_id == s.user_id && m.deleted_at.is_none()
            })
        };
        let mut v: Vec<OrgView> = self
            .orgs
            .iter()
            .filter(|(n, _)| n.kind != "AGENT" && n.kind != "SYSTEM")
            .filter(|(n, _)| s.accessible.contains(&n.id) || member(n.id))
            .filter(|(n, _)| s.include_deleted || n.is_deleted == 0)
            .filter(|(n, _)| s.status.is_none_or(|st| n.status == st))
            .filter(|(n, _)| s.parent.is_none_or(|p| p.is_some() && n.parent_id == p))
            .filter(|(n, _)| !s.root_only || n.parent_id.is_none())
            .map(|(n, p)| self.view(n, p))
            .collect();
        v.sort_by_key(|o| o.id);
        let total = v.len() as u64;
        let page = v
            .into_iter()
            .skip(s.offset as usize)
            .take(s.limit.map_or(usize::MAX, |l| l as usize))
            .collect();
        Ok((page, total))
    }
}
