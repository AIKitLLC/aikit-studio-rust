//! The org action table of lumilink-be `shared/org-permissions.ts` and the check of
//! `OrgAuthorizationService.canUserPerform` (7732475), for GetOrgManagementPermissions.
//!
//! WHY a copy of the whole table: the old route lists every action, in enum order, with its
//! label, so the frontend shows the same buttons whichever backend answers. A row out of order
//! or a changed label is a visible change.

use super::role::MemberRole;

const ALL: &[&str] = &["OWNER", "ADMIN", "MEMBER", "VIEWER"];
const OA: &[&str] = &["OWNER", "ADMIN"];
const O: &[&str] = &["OWNER"];
const NONE: &[&str] = &[];

/// (action, label, roles allowed, root owner only), in OrgAction's order.
const ACTIONS: [(&str, &str, &[&str], bool); 28] = [
    ("org:create", "Create Organization", ALL, false),
    ("org:create_sub_org", "Create Sub-Organization", O, false),
    ("org:read", "View Organization Details", ALL, false),
    ("org:update", "Update Organization", O, false),
    ("org:delete", "Delete Organization", NONE, true),
    ("org:restore", "Restore Organization", O, false),
    ("org:toggle_status", "Toggle Organization Status", O, false),
    (
        "org:update_business_activities",
        "Update Business Activities",
        O,
        false,
    ),
    ("org:manage_domains", "Manage Allowed Domains", OA, false),
    (
        "org:manage_join_requests",
        "Manage Join Requests",
        OA,
        false,
    ),
    ("org:invite_member", "Invite Member", OA, false),
    ("org:remove_member", "Remove Member", OA, false),
    ("org:update_member_role", "Update Member Role", OA, false),
    ("org:list_members", "View Member List", ALL, false),
    ("org:leave", "Leave Organization", ALL, false),
    ("org:manage_agents", "Manage Agents", OA, false),
    ("org:cancel_invitation", "Cancel Invitation", OA, false),
    ("org:resend_invitation", "Resend Invitation", OA, false),
    ("org:list_invitations", "View Invitations", OA, false),
    ("org:update_parent", "Move Organization", O, false),
    ("org:view_children", "View Child Organizations", ALL, false),
    ("org:view_descendants", "View All Descendants", ALL, false),
    ("org:view_ancestors", "View Parent Chain", ALL, false),
    ("org:view_tree", "View Hierarchy Tree", ALL, false),
    (
        "org:view_permission_matrix",
        "View Permission Matrix",
        ALL,
        false,
    ),
    (
        "org:view_management_permissions",
        "View Management Permissions",
        ALL,
        false,
    ),
    ("org:view_audit_log", "View Audit Logs", OA, false),
    (
        "org:transfer_root_ownership",
        "Transfer Root Ownership",
        NONE,
        true,
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permission {
    pub action: &'static str,
    pub label: &'static str,
    pub allowed: bool,
    pub requires_root_owner: bool,
}

/// ManagementPermissionsResponseDto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagementPermissions {
    pub user_role: MemberRole,
    pub is_root_owner: bool,
    pub permissions: Vec<Permission>,
}

/// Root-owner-only actions ask whether the caller is the root owner; the rest ask the table.
pub fn management_permissions(
    user_id: i64,
    role: MemberRole,
    root_owner_id: i64,
) -> ManagementPermissions {
    let is_root_owner = user_id == root_owner_id;
    let permissions = ACTIONS
        .iter()
        .map(|&(action, label, roles, root_only)| Permission {
            action,
            label,
            allowed: if root_only {
                is_root_owner
            } else {
                roles.contains(&role.as_str())
            },
            requires_root_owner: root_only,
        })
        .collect();
    ManagementPermissions {
        user_role: role,
        is_root_owner,
        permissions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_root_owner_matches_the_old_answer() {
        let p = management_permissions(1, MemberRole::Admin, 1);
        assert_eq!(p.permissions.len(), 28);
        let allowed: Vec<&str> = p
            .permissions
            .iter()
            .filter(|x| !x.allowed)
            .map(|x| x.action)
            .collect();
        // Measured on the old Worker 2026-12-22 for an ADMIN who is root owner.
        assert_eq!(
            allowed,
            [
                "org:create_sub_org",
                "org:update",
                "org:restore",
                "org:toggle_status",
                "org:update_business_activities",
                "org:update_parent"
            ]
        );
        let viewer = management_permissions(2, MemberRole::Viewer, 1);
        assert!(!viewer.is_root_owner);
        assert!(
            viewer
                .permissions
                .iter()
                .all(|x| !x.requires_root_owner || !x.allowed)
        );
    }
}
