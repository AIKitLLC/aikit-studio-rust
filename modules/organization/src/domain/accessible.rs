//! Every org a user can reach, with the role they hold there.
//!
//! Ported from `findAccessibleUserOrgRoles.ts` and `resolveAccessibleOrgRoles` in
//! `domain/org-hierarchy-role.ts` (lumilink-be 7732475). WHY pure: the org list scopes its
//! results by this set, so a wrong walk shows a user orgs they cannot open. The storage side
//! only fetches rows; the walk below is the rule, pinned by the unit tests.

use std::collections::{HashMap, HashSet};

use super::role::MemberRole;

const ACTIVE: &str = "Active";

/// One of the user's own memberships, already limited to live rows with a known role in a
/// not deleted, Active, non-SYSTEM org (ACTIVE_MEMBER_ORG and VALID_ROLE).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectRole {
    pub organization_id: i64,
    pub role: MemberRole,
    pub parent_id: Option<i64>,
    pub path: String,
}

/// An org below one of the user's OWNER or ADMIN orgs (non-SYSTEM, any status).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescendantNode {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub status: String,
    pub is_deleted: i64,
}

/// `VALID_ORG_PATH` = /^\/\d+(?:\/\d+)*$/ : "/1", "/1/58", never "", "/", "/1/" or "/x".
pub fn is_valid_org_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('/') else {
        return false;
    };
    rest.split('/')
        .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

/// The paths whose descendants the old code fetches: OWNER or ADMIN rows with a valid path.
/// Sorted and unique, as the old `Set` sends them.
pub fn admin_paths(direct: &[DirectRole]) -> Vec<String> {
    let mut paths: Vec<String> = direct
        .iter()
        .filter(|d| d.role.is_org_admin() && is_valid_org_path(&d.path))
        .map(|d| d.path.clone())
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

/// `resolveAccessibleOrgRoles`: direct roles, plus OWNER/ADMIN passed down through active,
/// unbroken parent links. A descendant that is deleted or not Active is left out, and stops
/// the walk for orgs below it.
pub fn resolve(direct: &[DirectRole], descendants: &[DescendantNode]) -> HashMap<i64, MemberRole> {
    let mut effective: HashMap<i64, MemberRole> = HashMap::new();
    let mut direct_admin: HashMap<i64, MemberRole> = HashMap::new();
    let mut nodes: HashMap<i64, (Option<i64>, bool)> = HashMap::new();

    for d in direct {
        let current = MemberRole::max(effective.get(&d.organization_id).copied(), Some(d.role));
        if let Some(role) = current {
            effective.insert(d.organization_id, role);
        }
        if d.role.is_org_admin() {
            let admin =
                MemberRole::max(direct_admin.get(&d.organization_id).copied(), Some(d.role));
            if let Some(role) = admin {
                direct_admin.insert(d.organization_id, role);
            }
        }
        nodes.insert(d.organization_id, (d.parent_id, true));
    }
    for n in descendants {
        let active = n.is_deleted == 0 && n.status == ACTIVE;
        nodes.insert(n.id, (n.parent_id, active));
    }

    for n in descendants {
        let Some(&(parent, true)) = nodes.get(&n.id) else {
            continue;
        };
        let mut inherited: Option<MemberRole> = None;
        let mut visited: HashSet<i64> = HashSet::from([n.id]);
        let mut parent_id = parent;
        while let Some(pid) = parent_id {
            if !visited.insert(pid) {
                break;
            }
            let Some(&(grand, true)) = nodes.get(&pid) else {
                break;
            };
            inherited = MemberRole::max(inherited, direct_admin.get(&pid).copied());
            parent_id = grand;
        }
        if inherited.is_some()
            && let Some(role) = MemberRole::max(effective.get(&n.id).copied(), inherited)
        {
            effective.insert(n.id, role);
        }
    }
    effective
}

#[cfg(test)]
mod tests {
    use super::*;
    use MemberRole::*;

    fn direct(org: i64, role: MemberRole, parent: Option<i64>, path: &str) -> DirectRole {
        DirectRole {
            organization_id: org,
            role,
            parent_id: parent,
            path: path.into(),
        }
    }

    fn below(id: i64, parent: i64, status: &str, deleted: i64) -> DescendantNode {
        DescendantNode {
            id,
            parent_id: Some(parent),
            status: status.into(),
            is_deleted: deleted,
        }
    }

    #[test]
    fn valid_paths_are_slash_numbers() {
        assert!(is_valid_org_path("/1"));
        assert!(is_valid_org_path("/1/58"));
        for bad in ["", "/", "/1/", "1/2", "/x", "/1//2", "/-1"] {
            assert!(!is_valid_org_path(bad), "{bad}");
        }
    }

    #[test]
    fn only_owner_and_admin_paths_are_walked() {
        let rows = [
            direct(1, Owner, None, "/1"),
            direct(2, Member, None, "/2"),
            direct(3, Admin, None, "/3/"),
            direct(4, Admin, None, "/4"),
            direct(5, Owner, None, "/1"),
        ];
        assert_eq!(admin_paths(&rows), vec!["/1".to_owned(), "/4".to_owned()]);
    }

    #[test]
    fn admin_role_reaches_active_descendants_only() {
        let rows = [direct(1, Admin, None, "/1")];
        let tree = [
            below(2, 1, "Active", 0),
            below(3, 2, "Active", 0),
            below(4, 1, "Inactive", 0),
            below(5, 4, "Active", 0),
            below(6, 1, "Active", 1),
        ];
        let got = resolve(&rows, &tree);
        assert_eq!(got.get(&1), Some(&Admin));
        assert_eq!(got.get(&2), Some(&Admin));
        assert_eq!(got.get(&3), Some(&Admin));
        assert_eq!(got.get(&4), None, "inactive org itself");
        assert_eq!(got.get(&5), None, "below an inactive org");
        assert_eq!(got.get(&6), None, "deleted org");
    }

    #[test]
    fn direct_role_keeps_the_higher_of_direct_and_inherited() {
        let rows = [
            direct(1, Owner, None, "/1"),
            direct(2, Viewer, Some(1), "/1/2"),
        ];
        let got = resolve(&rows, &[below(2, 1, "Active", 0)]);
        assert_eq!(got.get(&2), Some(&Owner));
    }

    #[test]
    fn member_role_passes_nothing_down() {
        let rows = [direct(1, Member, None, "/1")];
        let got = resolve(&rows, &[below(2, 1, "Active", 0)]);
        assert_eq!(got.get(&2), None);
        assert_eq!(got.get(&1), Some(&Member));
    }

    #[test]
    fn a_parent_cycle_stops_the_walk() {
        let rows = [direct(1, Admin, None, "/1")];
        let tree = [
            DescendantNode {
                id: 2,
                parent_id: Some(3),
                status: "Active".into(),
                is_deleted: 0,
            },
            DescendantNode {
                id: 3,
                parent_id: Some(2),
                status: "Active".into(),
                is_deleted: 0,
            },
        ];
        let got = resolve(&rows, &tree);
        assert_eq!(got.get(&2), None);
        assert_eq!(got.get(&3), None);
    }
}
