//! One organization as the hierarchy reads return it (OrganizationResponseDto, built by
//! PrismaOrganizationQueryService.mapToDto, 7732475), and the path rules of OrgPath.vo.ts.
//!
//! WHY the settings stay a raw string here: the old code merges them with defaults at read
//! time (parseSettings). That merge is JSON shaping, so it lives in the HTTP wire layer. Only
//! the "is it JSON at all" check lives here, because the old code throws it inside the org
//! lookup, before the role check, and the use cases must keep that order.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgView {
    pub id: i64,
    pub public_id: String,
    pub name: String,
    pub slug: String,
    pub root_owner_id: i64,
    pub parent_id: Option<i64>,
    pub path: String,
    pub status: String,
    /// D1's `settings` column as stored (JSON text or NULL).
    pub settings: Option<String>,
    pub is_deleted: bool,
    pub deleted_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl OrgView {
    /// `OrgPath.getDepth`: "/" is 0, otherwise the number of non-empty segments.
    pub fn depth(&self) -> usize {
        segments(&self.path).count()
    }

    /// `parseSettings` throws InvalidSettingsError when a non-empty string is not JSON.
    /// `Some(reason)` then; NULL and "" read as the defaults.
    pub fn settings_error(&self) -> Option<String> {
        let raw = self.settings.as_deref().filter(|s| !s.is_empty())?;
        serde_json::from_str::<serde::de::IgnoredAny>(raw)
            .err()
            .map(|e| e.to_string())
    }
}

/// One org with its subtree, for the tree read (OrganizationHierarchyDto).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgTree {
    pub org: OrgView,
    pub children: Vec<OrgTree>,
}

fn segments(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|s| !s.is_empty())
}

/// `OrgPath.getAncestorIds`: every id in the path but the last. A segment that is not a
/// number is skipped (the old code gets NaN, which matches no row).
pub fn ancestor_ids(path: &str) -> Vec<i64> {
    let all: Vec<&str> = segments(path).collect();
    let n = all.len().saturating_sub(1);
    all[..n].iter().filter_map(|s| s.parse().ok()).collect()
}

/// `getHierarchyTree`: the root, with each descendant hung under its parent, siblings in
/// the order the store returned them (path order).
pub fn build_tree(root: OrgView, descendants: Vec<OrgView>) -> OrgTree {
    fn hang(parent_id: i64, rest: &[OrgView]) -> Vec<OrgTree> {
        rest.iter()
            .filter(|o| o.parent_id == Some(parent_id))
            .map(|o| OrgTree {
                org: o.clone(),
                children: hang(o.id, rest),
            })
            .collect()
    }
    let children = hang(root.id, &descendants);
    OrgTree {
        org: root,
        children,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn org(id: i64, parent: Option<i64>, path: &str) -> OrgView {
        OrgView {
            id,
            public_id: format!("p{id}"),
            name: format!("o{id}"),
            slug: format!("s{id}"),
            root_owner_id: 1,
            parent_id: parent,
            path: path.into(),
            status: "Active".into(),
            settings: None,
            is_deleted: false,
            deleted_at: None,
            created_at: "2026-12-22T00:00:00.000Z".into(),
            updated_at: "2026-12-22T00:00:00.000Z".into(),
        }
    }

    #[test]
    fn depth_and_ancestors_follow_org_path() {
        assert_eq!(org(1, None, "/").depth(), 0);
        assert_eq!(org(1, None, "/1").depth(), 1);
        assert_eq!(org(5, Some(2), "/1/2/5").depth(), 3);
        assert_eq!(ancestor_ids("/1/2/5"), vec![1, 2]);
        assert!(ancestor_ids("/1").is_empty());
        assert!(ancestor_ids("/").is_empty());
    }

    #[test]
    fn tree_hangs_children_under_parents() {
        let t = build_tree(
            org(1, None, "/1"),
            vec![
                org(2, Some(1), "/1/2"),
                org(3, Some(2), "/1/2/3"),
                org(4, Some(1), "/1/4"),
            ],
        );
        assert_eq!(t.children.len(), 2);
        assert_eq!(t.children[0].org.id, 2);
        assert_eq!(t.children[0].children[0].org.id, 3);
        assert!(t.children[1].children.is_empty());
    }
}
