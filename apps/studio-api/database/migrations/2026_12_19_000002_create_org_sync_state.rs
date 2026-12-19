//! Where the copier keeps its watermarks and when the last pull finished (ADR-001, ADR-004).
//! Rows: "organization" and "member" (watermark), "pull" (done_ms, read by the lag check).

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE org_sync_state (
            name TEXT PRIMARY KEY,
            updated_ms BIGINT NOT NULL DEFAULT 0,
            last_id BIGINT NOT NULL DEFAULT 0,
            done_ms BIGINT NULL,
            changed_at TIMESTAMPTZ(3) NOT NULL DEFAULT now()
        )"#,
    )
    .statement()
    .await?;
    Ok(())
}
