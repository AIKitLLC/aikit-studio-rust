//! W1-c2: GET /organizations/{id}/locale-defaults returns the org's stored defaults, so the
//! read copy needs the two columns (LOC-05, TIME-03).
//!
//! WHY reset the organization watermark again: rows copied before this migration lack the two
//! columns, and the pull only fetches rows past the watermark.

use laravel::db::Transaction;

const STATEMENTS: &[&str] = &[
    r#"ALTER TABLE "Organization"
        ADD COLUMN "defaultLocale" TEXT NULL,
        ADD COLUMN "defaultTimeZone" TEXT NULL"#,
    r#"UPDATE org_sync_state SET updated_ms = 0, last_id = 0, changed_at = now() WHERE name = 'organization'"#,
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in STATEMENTS {
        tx.query(*sql).statement().await?;
    }
    Ok(())
}
