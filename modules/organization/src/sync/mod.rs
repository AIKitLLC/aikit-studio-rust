//! The one-way copy D1 -> Postgres read model (ADR-001 M1, ADR-004).
//!
//! WHY here and not in the app: the copy rules (watermark, lookback, tombstones, lag) decide
//! whether a revoked member can still be read. They are plain logic and must be unit tested
//! without D1, Postgres or HTTP. Adapters implement `SyncSource` and `SyncSink`.

pub mod lag;
mod pull;
mod reconcile;
pub mod rows;
pub mod watermark;

pub use pull::{PullReport, pull_once};
pub use reconcile::{ReconcileReport, reconcile_once};
pub use rows::{IdTable, MemberRow, OrgRow, UserRow};
pub use watermark::{ChangeTable, Watermark};

/// A failure of either side. The text is for logs only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncError(pub String);

impl std::fmt::Display for SyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SyncError {}

/// The old side: the read-only sync Worker in front of D1.
pub trait SyncSource {
    fn org_changes(
        &self,
        after: Watermark,
        limit: u32,
    ) -> impl Future<Output = Result<Vec<OrgRow>, SyncError>> + Send;
    fn member_changes(
        &self,
        after: Watermark,
        limit: u32,
    ) -> impl Future<Output = Result<Vec<MemberRow>, SyncError>> + Send;
    fn users_by_ids(
        &self,
        ids: &[i64],
    ) -> impl Future<Output = Result<Vec<UserRow>, SyncError>> + Send;
    fn orgs_by_ids(
        &self,
        ids: &[i64],
    ) -> impl Future<Output = Result<Vec<OrgRow>, SyncError>> + Send;
    fn members_by_ids(
        &self,
        ids: &[i64],
    ) -> impl Future<Output = Result<Vec<MemberRow>, SyncError>> + Send;
    /// Ids greater than `after_id`, ascending, at most `limit`.
    fn ids(
        &self,
        table: IdTable,
        after_id: i64,
        limit: u32,
    ) -> impl Future<Output = Result<Vec<i64>, SyncError>> + Send;
}

/// The new side: the Postgres read model.
pub trait SyncSink {
    fn watermark(
        &self,
        table: ChangeTable,
    ) -> impl Future<Output = Result<Option<Watermark>, SyncError>> + Send;
    fn save_watermark(
        &self,
        table: ChangeTable,
        wm: Watermark,
    ) -> impl Future<Output = Result<(), SyncError>> + Send;
    fn upsert_orgs(&self, rows: &[OrgRow]) -> impl Future<Output = Result<(), SyncError>> + Send;
    fn upsert_members(
        &self,
        rows: &[MemberRow],
    ) -> impl Future<Output = Result<(), SyncError>> + Send;
    fn upsert_users(&self, rows: &[UserRow]) -> impl Future<Output = Result<(), SyncError>> + Send;
    /// Every id the read model holds for the table, ascending.
    fn ids(&self, table: IdTable) -> impl Future<Output = Result<Vec<i64>, SyncError>> + Send;
    /// User ids that copied members point at.
    fn referenced_user_ids(&self) -> impl Future<Output = Result<Vec<i64>, SyncError>> + Send;
    /// Rows that are gone from D1: orgs become isDeleted=1, members get deletedAt (if not set),
    /// users are removed. updatedAt is left alone so a later real change still wins.
    fn mark_gone(
        &self,
        table: IdTable,
        ids: &[i64],
    ) -> impl Future<Output = Result<(), SyncError>> + Send;
    /// When the last pull finished without error (epoch ms). Reads use it for the lag check.
    fn mark_pull_done(&self, at_ms: i64) -> impl Future<Output = Result<(), SyncError>> + Send;
}
