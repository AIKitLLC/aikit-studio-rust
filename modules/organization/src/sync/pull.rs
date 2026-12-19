//! One pull: organizations, then members with their users, from the watermark minus lookback.

use std::collections::BTreeSet;

use super::watermark::{ChangeTable, Watermark, start_from};
use super::{MemberRow, OrgRow, SyncError, SyncSink, SyncSource};

/// The sync Worker answers at most 500 ids per call.
const IDS_PER_CALL: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PullReport {
    pub orgs: usize,
    pub members: usize,
    pub users: usize,
}

/// Copies every change since the stored watermark (minus lookback) and records `started_ms` as
/// the pull's time. WHY the start time and not the end: the copy is only as fresh as the moment
/// its reads began, so the lag check stays on the safe side.
pub async fn pull_once<S: SyncSource, K: SyncSink>(
    source: &S,
    sink: &K,
    started_ms: i64,
    prev_batch_ms: i64,
    page: u32,
) -> Result<PullReport, SyncError> {
    let mut report = PullReport::default();

    // Organizations first: the access check walks them.
    let stored = sink.watermark(ChangeTable::Organization).await?;
    let mut cursor = start_from(stored, prev_batch_ms);
    loop {
        let rows: Vec<OrgRow> = source.org_changes(cursor, page).await?;
        if rows.is_empty() {
            break;
        }
        sink.upsert_orgs(&rows).await?;
        report.orgs += rows.len();
        let last = rows.last().expect("non-empty");
        cursor = Watermark {
            updated_ms: last.updated_ms,
            id: last.id,
        };
        if rows.len() < page as usize {
            break;
        }
    }
    sink.save_watermark(
        ChangeTable::Organization,
        stored.unwrap_or_default().max(cursor),
    )
    .await?;

    let stored = sink.watermark(ChangeTable::Member).await?;
    let mut cursor = start_from(stored, prev_batch_ms);
    loop {
        let rows: Vec<MemberRow> = source.member_changes(cursor, page).await?;
        if rows.is_empty() {
            break;
        }
        // Users before members, so a member never reads without its user.
        let user_ids: Vec<i64> = rows
            .iter()
            .map(|m| m.user_id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        for chunk in user_ids.chunks(IDS_PER_CALL) {
            let users = source.users_by_ids(chunk).await?;
            sink.upsert_users(&users).await?;
            report.users += users.len();
        }
        sink.upsert_members(&rows).await?;
        report.members += rows.len();
        let last = rows.last().expect("non-empty");
        cursor = Watermark {
            updated_ms: last.updated_ms,
            id: last.id,
        };
        if rows.len() < page as usize {
            break;
        }
    }
    sink.save_watermark(ChangeTable::Member, stored.unwrap_or_default().max(cursor))
        .await?;

    sink.mark_pull_done(started_ms).await?;
    Ok(report)
}
