//! The nightly two-way check (ADR-001). WHY: a hard delete (an org or a user deleted, with
//! cascades to members) leaves no updatedAt to pull, so only a full id comparison finds it; and
//! a row the pull missed for any reason is copied here.
//!
//! Users are different: D1's User has no updatedAt, so a changed email or userName is only seen
//! by re-reading. Reconcile refreshes every copied user, and copies only users that a copied
//! member points at (the read model needs no one else's email).
//!
//! Order matters: the read model's ids are read BEFORE the source's. A row copied after that
//! snapshot is not in it, so it can never be marked gone by mistake; ids are never reused
//! (Prisma AUTOINCREMENT on SQLite).
//!
//! Safety stop (ADR-001 risk 5, a D1 being restored): if the source has no ids while the read
//! model has some, or more than `max_gone_ratio` of the read model would go, nothing is marked
//! and the run fails, so a person looks first.

use std::collections::BTreeSet;

use super::{IdTable, SyncError, SyncSink, SyncSource};

const IDS_PER_CALL: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReconcileReport {
    /// Per table, in the order organization, member, user.
    pub gone: [usize; 3],
    /// Rows copied (users: refreshed or added), same order.
    pub copied: [usize; 3],
}

pub async fn reconcile_once<S: SyncSource, K: SyncSink>(
    source: &S,
    sink: &K,
    max_gone_ratio: f64,
) -> Result<ReconcileReport, SyncError> {
    let mut report = ReconcileReport::default();
    for (i, table) in [IdTable::Organization, IdTable::Member, IdTable::User]
        .into_iter()
        .enumerate()
    {
        let local: BTreeSet<i64> = sink.ids(table).await?.into_iter().collect();
        let remote = all_source_ids(source, table).await?;

        let gone: Vec<i64> = local.difference(&remote).copied().collect();
        if !local.is_empty()
            && (remote.is_empty() || gone.len() as f64 > max_gone_ratio * local.len() as f64)
        {
            return Err(SyncError(format!(
                "reconcile stopped on {}: {} of {} rows would be marked gone (source has {})",
                table.as_str(),
                gone.len(),
                local.len(),
                remote.len()
            )));
        }
        for chunk in gone.chunks(IDS_PER_CALL) {
            sink.mark_gone(table, chunk).await?;
        }
        report.gone[i] = gone.len();

        let to_copy: Vec<i64> = match table {
            IdTable::User => {
                // Refresh every kept user, and add users that copied members need.
                let needed: BTreeSet<i64> = sink.referenced_user_ids().await?.into_iter().collect();
                local
                    .intersection(&remote)
                    .chain(needed.difference(&local).filter(|id| remote.contains(id)))
                    .copied()
                    .collect()
            }
            _ => remote.difference(&local).copied().collect(),
        };
        for chunk in to_copy.chunks(IDS_PER_CALL) {
            match table {
                IdTable::Organization => {
                    sink.upsert_orgs(&source.orgs_by_ids(chunk).await?).await?
                }
                IdTable::User => {
                    sink.upsert_users(&source.users_by_ids(chunk).await?)
                        .await?
                }
                IdTable::Member => {
                    sink.upsert_members(&source.members_by_ids(chunk).await?)
                        .await?
                }
            }
        }
        report.copied[i] = to_copy.len();
    }
    Ok(report)
}

async fn all_source_ids<S: SyncSource>(
    source: &S,
    table: IdTable,
) -> Result<BTreeSet<i64>, SyncError> {
    let mut out = BTreeSet::new();
    let mut after = 0;
    loop {
        let ids = source.ids(table, after, IDS_PER_CALL as u32).await?;
        let Some(&last) = ids.last() else { break };
        let full = ids.len() == IDS_PER_CALL;
        out.extend(ids);
        if !full {
            break;
        }
        after = last;
    }
    Ok(out)
}
