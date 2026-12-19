//! Member roles and their order. Source: `domain/types/MemberRole.enum.ts` (ROLE_HIERARCHY)
//! and `domain/org-hierarchy-role.ts` (OWNER/ADMIN inherit downward, MEMBER/VIEWER stay local).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MemberRole {
    Owner,
    Admin,
    Member,
    Viewer,
}

impl MemberRole {
    /// Only the four known roles parse. A stored row with another value (a legacy role)
    /// never grants anything, as `VALID_ROLE` filters it out in the old query service.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "OWNER" => Some(Self::Owner),
            "ADMIN" => Some(Self::Admin),
            "MEMBER" => Some(Self::Member),
            "VIEWER" => Some(Self::Viewer),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "OWNER",
            Self::Admin => "ADMIN",
            Self::Member => "MEMBER",
            Self::Viewer => "VIEWER",
        }
    }

    /// ROLE_HIERARCHY: OWNER 4, ADMIN 3, MEMBER 2, VIEWER 1.
    pub fn rank(self) -> u8 {
        match self {
            Self::Owner => 4,
            Self::Admin => 3,
            Self::Member => 2,
            Self::Viewer => 1,
        }
    }

    /// OWNER and ADMIN are the roles an ancestor org passes down.
    pub fn is_org_admin(self) -> bool {
        matches!(self, Self::Owner | Self::Admin)
    }

    /// `maxOrgRole`: the higher of two roles; ties keep the first.
    pub fn max(a: Option<Self>, b: Option<Self>) -> Option<Self> {
        match (a, b) {
            (None, b) => b,
            (a, None) => a,
            (Some(a), Some(b)) => Some(if a.rank() >= b.rank() { a } else { b }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MemberRole::{self, *};

    #[test]
    fn parses_only_the_four_roles() {
        assert_eq!(MemberRole::parse("OWNER"), Some(Owner));
        assert_eq!(MemberRole::parse("VIEWER"), Some(Viewer));
        assert_eq!(MemberRole::parse("LEGACY"), None);
        assert_eq!(MemberRole::parse("owner"), None);
    }

    #[test]
    fn max_keeps_the_higher_role() {
        assert_eq!(MemberRole::max(Some(Member), Some(Admin)), Some(Admin));
        assert_eq!(MemberRole::max(Some(Owner), Some(Admin)), Some(Owner));
        assert_eq!(MemberRole::max(None, Some(Viewer)), Some(Viewer));
        assert_eq!(MemberRole::max(None, None), None);
    }
}
