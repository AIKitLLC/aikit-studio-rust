//! What a member read returns, before any wire format. Timestamps are already the ISO 8601
//! strings the old backend sends (`Date.toISOString()`, UTC, 3 fraction digits), because the
//! storage adapter is the one place that knows how the column is stored.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserView {
    pub id: i64,
    pub email: String,
    pub user_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberView {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    /// Kept as stored: the old HTTP list does not filter unknown roles out.
    pub role: String,
    pub is_root_owner: bool,
    pub joined_at: String,
    pub deleted_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub user: UserView,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberPage {
    pub data: Vec<MemberView>,
    pub total: u64,
    pub page: u64,
    pub limit: u64,
    pub total_pages: u64,
}
