//! W1: the hierarchy reads (ancestors, children, descendants, tree) return the whole
//! OrganizationResponseDto, so the read model needs the org's own columns too.
//!
//! WHY "updatedIso" next to "updatedAt": "updatedAt" holds the copier's watermark value
//! (julianday-normalized ms, ADR-004); "updatedIso" is the wire value the Worker formatted.
//! WHY reset the organization watermark: rows copied before this migration lack the new
//! columns, and the pull only fetches rows past the watermark. Starting from 0 recopies all
//! orgs once (111 rows on prod, 2026-12-19).

use laravel::db::Transaction;

const STATEMENTS: &[&str] = &[
    r#"ALTER TABLE "Organization"
        ADD COLUMN "publicId" TEXT NULL,
        ADD COLUMN name TEXT NULL,
        ADD COLUMN slug TEXT NULL,
        ADD COLUMN "rootOwnerId" BIGINT NULL,
        ADD COLUMN settings TEXT NULL,
        ADD COLUMN "deletedAt" TIMESTAMPTZ(3) NULL,
        ADD COLUMN "createdAt" TIMESTAMPTZ(3) NULL,
        ADD COLUMN "updatedIso" TIMESTAMPTZ(3) NULL"#,
    // Children by parent, descendants by path prefix.
    r#"CREATE INDEX "Organization_live_by_parent" ON "Organization" ("parentId") WHERE "isDeleted" = 0"#,
    r#"CREATE INDEX "Organization_path_c" ON "Organization" (path COLLATE "C")"#,
    r#"UPDATE org_sync_state SET updated_ms = 0, last_id = 0, changed_at = now() WHERE name = 'organization'"#,
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in STATEMENTS {
        tx.query(*sql).statement().await?;
    }
    Ok(())
}
