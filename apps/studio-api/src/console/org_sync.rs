//! The copier's commands (ADR-001 M1). `org-sync:watch` is the process to keep running next to
//! the API (pull every 15 s); `org-sync:reconcile` runs nightly; `org-sync:pull` is one pass.

use laravel::config::Section;
use laravel::console::{Console, command};
use organization::sync::{SyncError, pull_once, reconcile_once};

use crate::config::org_sync::OrgSync;
use crate::platform::{HttpSyncSource, PgSyncSink, clock::now_ms};

const PAGE: u32 = 500;

fn source(cfg: &OrgSync) -> Result<HttpSyncSource, SyncError> {
    match (cfg.url.as_deref(), cfg.hmac_key.as_deref()) {
        (Some(url), Some(key)) if !url.is_empty() && !key.is_empty() => {
            Ok(HttpSyncSource::new(url, key))
        }
        _ => Err(SyncError(
            "set ORG_SYNC_URL and ORG_SYNC_HMAC_KEY to run the copier".into(),
        )),
    }
}

/// Copy organization changes from D1 to the read model once.
#[command("org-sync:pull")]
pub async fn pull(console: &mut Console, cfg: Section<OrgSync>) -> laravel::Result<()> {
    let src = source(&cfg)?;
    let started = now_ms();
    let r = pull_once(&src, &PgSyncSink, started, 0, PAGE).await?;
    console.info(format!(
        "pulled orgs={} members={} users={} in {} ms",
        r.orgs,
        r.members,
        r.users,
        now_ms() - started
    ));
    Ok(())
}

/// Pull every few seconds until stopped. A failed pull is logged and retried on the next tick;
/// reads go stale (503) after ORG_READ_MAX_LAG_SECONDS, never wrong.
#[command("org-sync:watch")]
pub async fn watch(
    /// Seconds between pulls (ADR-001: 15).
    #[arg(long, default_value_t = 15)]
    interval: u64,
    console: &mut Console,
    cfg: Section<OrgSync>,
) -> laravel::Result<()> {
    let src = source(&cfg)?;
    let mut prev_batch_ms = 0;
    loop {
        let started = now_ms();
        match pull_once(&src, &PgSyncSink, started, prev_batch_ms, PAGE).await {
            Ok(r) => {
                prev_batch_ms = now_ms() - started;
                if r.orgs + r.members + r.users > 0 {
                    console.info(format!(
                        "pulled orgs={} members={} users={} in {prev_batch_ms} ms",
                        r.orgs, r.members, r.users
                    ));
                }
            }
            Err(e) => console.error(format!("pull failed: {e}")),
        }
        tokio::time::sleep(std::time::Duration::from_secs(interval)).await;
    }
}

/// Compare every id with D1: mark rows gone from D1, copy rows the pull missed, refresh users.
#[command("org-sync:reconcile")]
pub async fn reconcile(
    /// Refuse to mark more than this share of a table gone (a D1 being restored looks empty).
    #[arg(long, default_value_t = 0.2)]
    max_gone_ratio: f64,
    console: &mut Console,
    cfg: Section<OrgSync>,
) -> laravel::Result<()> {
    let src = source(&cfg)?;
    let r = reconcile_once(&src, &PgSyncSink, max_gone_ratio).await?;
    console.info(format!(
        "reconcile gone org/member/user={:?} copied={:?}",
        r.gone, r.copied
    ));
    Ok(())
}
