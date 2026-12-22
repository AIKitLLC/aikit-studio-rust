//! W1-c4: GET /organizations sorts by `createdAt DESC` on D1's raw text.
//!
//! WHY a raw copy next to "createdAt": prod D1 stores org createdAt in two text forms
//! ("2026-11-07 16:49:23" from SQL defaults, "2026-11-06T23:44:16.342+00:00" from Prisma;
//! 53 and 59 rows, read 2026-12-22). SQLite compares the text byte by byte, so on one day
//! every space-form row sorts below every T-form row, whatever the time. The parsed
//! TIMESTAMPTZ cannot give that order back; the raw text, compared COLLATE "C", does.
//!
//! WHY reset the organization watermark: rows copied before this migration lack the column,
//! and the pull only fetches rows past the watermark.

use laravel::db::Transaction;

const STATEMENTS: &[&str] = &[
    r#"ALTER TABLE "Organization" ADD COLUMN "createdAtRaw" TEXT NULL"#,
    r#"UPDATE org_sync_state SET updated_ms = 0, last_id = 0, changed_at = now() WHERE name = 'organization'"#,
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in STATEMENTS {
        tx.query(*sql).statement().await?;
    }
    Ok(())
}
