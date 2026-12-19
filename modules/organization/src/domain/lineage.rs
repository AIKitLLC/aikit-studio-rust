//! An org and its active ancestors, nearest first: `[self, parent, ..., root]`.
//!
//! Ported from `infrastructure/query-services/findOrganizationLineage.ts` and
//! `domain/org-hierarchy-role.ts` (lumilink-be 7732475). WHY it is pure here: the walk is the
//! ORG-HR-04 fail-closed rule. A missing, soft-deleted or not Active org, or a SYSTEM org,
//! stops the chain, and an inactive parent passes no role down. Keeping it free of storage
//! lets the unit tests below pin every branch.

use std::collections::HashMap;

use super::role::MemberRole;

const ACTIVE: &str = "Active";
const SYSTEM: &str = "SYSTEM";

/// The columns of one `Organization` row that the walk reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgNode {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub status: String,
    /// D1 stores it as an integer, 0 = not deleted.
    pub is_deleted: i64,
    pub kind: String,
}

/// `LineageOptions` of the old code. The P1 member reads use the default (both false).
#[derive(Debug, Clone, Copy, Default)]
pub struct LineageOptions {
    pub allow_inactive_target: bool,
    pub allow_deleted_target: bool,
}

/// `pathIds`: the positive integer segments of a path such as "/1/58".
pub fn path_ids(path: &str) -> Vec<i64> {
    path.split('/')
        .filter_map(|segment| segment.trim().parse::<f64>().ok())
        .filter(|n| n.is_finite() && n.fract() == 0.0 && *n > 0.0 && *n <= i64::MAX as f64)
        .map(|n| n as i64)
        .collect()
}

/// The ids to load for a walk from `target`: the target first, then its path, no repeats.
pub fn ids_to_load(target: i64, path: &str) -> Vec<i64> {
    let mut ids = vec![target];
    for id in path_ids(path) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// Follows `parentId` from `target` through the loaded nodes. The path only says which rows
/// to load; a stale path never adds an org that is not really a parent.
pub fn walk(target: i64, nodes: &[OrgNode], options: LineageOptions) -> Vec<i64> {
    let by_id: HashMap<i64, &OrgNode> = nodes.iter().map(|n| (n.id, n)).collect();
    let mut lineage = Vec::new();
    let mut current = by_id.get(&target).copied();
    while let Some(node) = current {
        if node.kind == SYSTEM || lineage.contains(&node.id) {
            break;
        }
        let is_target = node.id == target;
        let deleted_ok = node.is_deleted == 0 || (is_target && options.allow_deleted_target);
        let status_ok = node.status == ACTIVE
            || (is_target && (options.allow_inactive_target || options.allow_deleted_target));
        if !deleted_ok || !status_ok {
            break;
        }
        lineage.push(node.id);
        current = node
            .parent_id
            .and_then(|parent| by_id.get(&parent).copied());
    }
    lineage
}

/// `resolveEffectiveOrgRole`: the direct role in `lineage[0]`, raised by any OWNER or ADMIN
/// role the user holds in an ancestor. Ancestors' MEMBER and VIEWER roles count for nothing.
pub fn effective_role(
    lineage: &[i64],
    memberships: &HashMap<i64, MemberRole>,
) -> Option<MemberRole> {
    let (first, ancestors) = lineage.split_first()?;
    let mut effective = memberships.get(first).copied();
    for ancestor in ancestors {
        if let Some(role) = memberships
            .get(ancestor)
            .copied()
            .filter(|r| r.is_org_admin())
        {
            effective = MemberRole::max(effective, Some(role));
        }
    }
    effective
}

#[cfg(test)]
mod tests {
    use super::*;
    use MemberRole::*;

    fn node(id: i64, parent: Option<i64>) -> OrgNode {
        OrgNode {
            id,
            parent_id: parent,
            status: "Active".into(),
            is_deleted: 0,
            kind: "TEAM".into(),
        }
    }

    #[test]
    fn path_ids_keeps_positive_integers_only() {
        assert_eq!(path_ids("/1/58"), vec![1, 58]);
        assert_eq!(path_ids("/1//x/0/-3/7/"), vec![1, 7]);
        assert_eq!(path_ids(""), Vec::<i64>::new());
        assert_eq!(ids_to_load(58, "/1/58"), vec![58, 1]);
    }

    #[test]
    fn walks_parent_links_nearest_first() {
        let nodes = [node(1, None), node(2, Some(1)), node(3, Some(2))];
        assert_eq!(walk(3, &nodes, LineageOptions::default()), vec![3, 2, 1]);
    }

    #[test]
    fn missing_target_has_no_lineage() {
        assert!(walk(9, &[node(1, None)], LineageOptions::default()).is_empty());
    }

    #[test]
    fn inactive_or_deleted_target_has_no_lineage_by_default() {
        let mut inactive = node(5, None);
        inactive.status = "Inactive".into();
        assert!(walk(5, &[inactive.clone()], LineageOptions::default()).is_empty());
        let opts = LineageOptions {
            allow_inactive_target: true,
            ..Default::default()
        };
        assert_eq!(walk(5, &[inactive], opts), vec![5]);

        let mut deleted = node(6, None);
        deleted.is_deleted = 1;
        assert!(walk(6, &[deleted.clone()], LineageOptions::default()).is_empty());
        let opts = LineageOptions {
            allow_deleted_target: true,
            ..Default::default()
        };
        assert_eq!(walk(6, &[deleted], opts), vec![6]);
    }

    #[test]
    fn inactive_ancestor_cuts_the_chain() {
        let mut parent = node(2, Some(1));
        parent.status = "Suspended".into();
        let nodes = [node(1, None), parent, node(3, Some(2))];
        assert_eq!(walk(3, &nodes, LineageOptions::default()), vec![3]);
    }

    #[test]
    fn system_org_and_cycles_stop_the_walk() {
        let mut system = node(1, None);
        system.kind = "SYSTEM".into();
        assert_eq!(
            walk(2, &[system, node(2, Some(1))], LineageOptions::default()),
            vec![2]
        );
        let cycle = [node(1, Some(2)), node(2, Some(1))];
        assert_eq!(walk(1, &cycle, LineageOptions::default()), vec![1, 2]);
    }

    #[test]
    fn ancestors_pass_down_only_owner_and_admin() {
        let lineage = [3, 2, 1];
        let m = HashMap::from([(3, Viewer), (2, Member), (1, Admin)]);
        assert_eq!(effective_role(&lineage, &m), Some(Admin));
        let m = HashMap::from([(2, Member)]);
        assert_eq!(effective_role(&lineage, &m), None);
        let m = HashMap::from([(3, Owner), (1, Admin)]);
        assert_eq!(effective_role(&lineage, &m), Some(Owner));
        assert_eq!(effective_role(&[], &m), None);
    }
}
