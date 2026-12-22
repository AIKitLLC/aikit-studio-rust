//! Rows as the sync Worker sends them (timestamps already ISO with Z, `updatedMs` normalized).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgRow {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub path: String,
    pub status: String,
    pub is_deleted: i64,
    pub kind: String,
    pub updated_ms: i64,
    /// Columns the hierarchy reads return (W1). `settings` is D1's JSON text as stored.
    pub public_id: String,
    pub name: String,
    pub slug: String,
    pub root_owner_id: i64,
    pub settings: Option<String>,
    pub deleted_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    /// LOC-05 and TIME-03 defaults as stored (W1-c2); checked on read, not on copy.
    pub default_locale: Option<String>,
    pub default_time_zone: Option<String>,
    /// `createdAt` as D1 stores the text; the org list sorts on it (W1-c4).
    pub created_at_raw: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberRow {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    pub role: String,
    pub is_root_owner: bool,
    pub joined_at: String,
    pub deleted_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub updated_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRow {
    pub id: i64,
    pub email: String,
    pub user_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdTable {
    Organization,
    Member,
    User,
}

impl IdTable {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Organization => "organization",
            Self::Member => "member",
            Self::User => "user",
        }
    }
}
