//! `SyncSink` on the Postgres read model. Upserts are idempotent and never move a row back in
//! time: an update applies only when the incoming updatedAt is not older than the stored one.
//! WHY chunked `jsonb_to_recordset`: batches are at most 500 rows, so one statement per chunk
//! cuts N round-trips to ceil(N / 500) while keeping a single cached prepared statement regardless
//! of batch size (and `laravel-rust-database` 0.4.0 `Value` has no native SQL array variant).
//! `ROWS FROM(...) WITH ORDINALITY` + `DISTINCT ON (r.id)` resolves duplicate ids inside a chunk
//! using the exact same timestamp ordering and last-row tie-break as sequential execution.

use laravel::db;
use organization::sync::{
    ChangeTable, IdTable, MemberRow, OrgRow, SyncError, SyncSink, UserRow, Watermark,
};
use serde::Serialize;

const BATCH_SIZE: usize = 500;

#[derive(Debug, Clone, Copy, Default)]
pub struct PgSyncSink;

fn err(e: impl std::fmt::Display) -> SyncError {
    SyncError(e.to_string())
}

#[derive(Serialize)]
struct OrgBatchRow<'a> {
    id: i64,
    parent_id: Option<i64>,
    path: &'a str,
    status: &'a str,
    is_deleted: i16,
    kind: &'a str,
    updated_ms: i64,
    public_id: &'a str,
    name: &'a str,
    slug: &'a str,
    root_owner_id: i64,
    settings: Option<&'a str>,
    deleted_at: Option<&'a str>,
    created_at: &'a str,
    updated_at: &'a str,
    default_locale: Option<&'a str>,
    default_time_zone: Option<&'a str>,
    created_at_raw: Option<&'a str>,
}

#[derive(Serialize)]
struct MemberBatchRow<'a> {
    id: i64,
    organization_id: i64,
    user_id: i64,
    role: &'a str,
    is_root_owner: bool,
    joined_at: &'a str,
    deleted_at: Option<&'a str>,
    created_at: &'a str,
    updated_at: &'a str,
}

#[derive(Serialize)]
struct UserBatchRow<'a> {
    id: i64,
    email: &'a str,
    user_name: &'a str,
}

impl SyncSink for PgSyncSink {
    async fn watermark(&self, table: ChangeTable) -> Result<Option<Watermark>, SyncError> {
        let name = table.as_str();
        let row = db::query!("SELECT updated_ms, last_id FROM org_sync_state WHERE name = {name}")
            .select_one()
            .await
            .map_err(err)?;
        match row {
            None => Ok(None),
            Some(r) => Ok(Some(Watermark {
                updated_ms: r.try_get("updated_ms").map_err(err)?,
                id: r.try_get("last_id").map_err(err)?,
            })),
        }
    }

    async fn save_watermark(&self, table: ChangeTable, wm: Watermark) -> Result<(), SyncError> {
        let (name, ms, id) = (table.as_str(), wm.updated_ms, wm.id);
        db::query!(
            "INSERT INTO org_sync_state (name, updated_ms, last_id) VALUES ({name}, {ms}, {id})
             ON CONFLICT (name) DO UPDATE SET updated_ms = EXCLUDED.updated_ms, last_id = EXCLUDED.last_id, changed_at = now()"
        )
        .statement()
        .await
        .map_err(err)?;
        Ok(())
    }

    async fn upsert_orgs(&self, rows: &[OrgRow]) -> Result<(), SyncError> {
        for chunk in rows.chunks(BATCH_SIZE) {
            let batch: Vec<OrgBatchRow<'_>> = chunk
                .iter()
                .map(|r| OrgBatchRow {
                    id: r.id,
                    parent_id: r.parent_id,
                    path: r.path.as_str(),
                    status: r.status.as_str(),
                    is_deleted: r.is_deleted as i16,
                    kind: r.kind.as_str(),
                    updated_ms: r.updated_ms,
                    public_id: r.public_id.as_str(),
                    name: r.name.as_str(),
                    slug: r.slug.as_str(),
                    root_owner_id: r.root_owner_id,
                    settings: r.settings.as_deref(),
                    deleted_at: r.deleted_at.as_deref(),
                    created_at: r.created_at.as_str(),
                    updated_at: r.updated_at.as_str(),
                    default_locale: r.default_locale.as_deref(),
                    default_time_zone: r.default_time_zone.as_deref(),
                    created_at_raw: r.created_at_raw.as_deref(),
                })
                .collect();
            let payload = serde_json::to_string(&batch).map_err(err)?;
            // "updatedAt" keeps the watermark ms (julianday-normalized); "updatedIso" is the
            // wire value, as the Worker formatted it.
            db::query!(
                r#"INSERT INTO "Organization" (id, "parentId", path, status, "isDeleted", kind, "updatedAt",
                     "publicId", name, slug, "rootOwnerId", settings, "deletedAt", "createdAt", "updatedIso",
                     "defaultLocale", "defaultTimeZone", "createdAtRaw", "copiedAt")
                   SELECT DISTINCT ON (r.id)
                     r.id, r.parent_id, r.path, r.status, r.is_deleted, r.kind,
                     to_timestamp(r.updated_ms::double precision / 1000),
                     r.public_id, r.name, r.slug, r.root_owner_id, r.settings,
                     r.deleted_at::timestamptz, r.created_at::timestamptz, r.updated_at::timestamptz,
                     r.default_locale, r.default_time_zone, r.created_at_raw, now()
                   FROM ROWS FROM(jsonb_to_recordset({payload}::jsonb) AS (
                     id bigint, parent_id bigint, path text, status text, is_deleted smallint, kind text,
                     updated_ms bigint, public_id text, name text, slug text, root_owner_id bigint,
                     settings text, deleted_at text, created_at text, updated_at text,
                     default_locale text, default_time_zone text, created_at_raw text
                   )) WITH ORDINALITY AS r(
                     id, parent_id, path, status, is_deleted, kind,
                     updated_ms, public_id, name, slug, root_owner_id,
                     settings, deleted_at, created_at, updated_at,
                     default_locale, default_time_zone, created_at_raw, ord
                   )
                   ORDER BY r.id, to_timestamp(r.updated_ms::double precision / 1000)::timestamptz(3) DESC, r.ord DESC
                   ON CONFLICT (id) DO UPDATE SET "parentId" = EXCLUDED."parentId", path = EXCLUDED.path,
                     status = EXCLUDED.status, "isDeleted" = EXCLUDED."isDeleted", kind = EXCLUDED.kind,
                     "updatedAt" = EXCLUDED."updatedAt", "publicId" = EXCLUDED."publicId", name = EXCLUDED.name,
                     slug = EXCLUDED.slug, "rootOwnerId" = EXCLUDED."rootOwnerId", settings = EXCLUDED.settings,
                     "deletedAt" = EXCLUDED."deletedAt", "createdAt" = EXCLUDED."createdAt",
                     "updatedIso" = EXCLUDED."updatedIso", "defaultLocale" = EXCLUDED."defaultLocale",
                     "defaultTimeZone" = EXCLUDED."defaultTimeZone",
                     "createdAtRaw" = EXCLUDED."createdAtRaw", "copiedAt" = now()
                   WHERE "Organization"."updatedAt" <= EXCLUDED."updatedAt""#
            )
            .statement()
            .await
            .map_err(err)?;
        }
        Ok(())
    }

    async fn upsert_members(&self, rows: &[MemberRow]) -> Result<(), SyncError> {
        for chunk in rows.chunks(BATCH_SIZE) {
            let batch: Vec<MemberBatchRow<'_>> = chunk
                .iter()
                .map(|r| MemberBatchRow {
                    id: r.id,
                    organization_id: r.organization_id,
                    user_id: r.user_id,
                    role: r.role.as_str(),
                    is_root_owner: r.is_root_owner,
                    joined_at: r.joined_at.as_str(),
                    deleted_at: r.deleted_at.as_deref(),
                    created_at: r.created_at.as_str(),
                    updated_at: r.updated_at.as_str(),
                })
                .collect();
            let payload = serde_json::to_string(&batch).map_err(err)?;
            db::query!(
                r#"INSERT INTO "OrganizationMember" (id, "organizationId", "userId", role, "isRootOwner", "joinedAt",
                     "deletedAt", "createdAt", "updatedAt", "copiedAt")
                   SELECT DISTINCT ON (r.id)
                     r.id, r.organization_id, r.user_id, r.role, r.is_root_owner,
                     r.joined_at::timestamptz, r.deleted_at::timestamptz,
                     r.created_at::timestamptz, r.updated_at::timestamptz, now()
                   FROM ROWS FROM(jsonb_to_recordset({payload}::jsonb) AS (
                     id bigint, organization_id bigint, user_id bigint, role text, is_root_owner boolean,
                     joined_at text, deleted_at text, created_at text, updated_at text
                   )) WITH ORDINALITY AS r(
                     id, organization_id, user_id, role, is_root_owner,
                     joined_at, deleted_at, created_at, updated_at, ord
                   )
                   ORDER BY r.id, r.updated_at::timestamptz(3) DESC, r.ord DESC
                   ON CONFLICT (id) DO UPDATE SET "organizationId" = EXCLUDED."organizationId",
                     "userId" = EXCLUDED."userId", role = EXCLUDED.role, "isRootOwner" = EXCLUDED."isRootOwner",
                     "joinedAt" = EXCLUDED."joinedAt", "deletedAt" = EXCLUDED."deletedAt",
                     "createdAt" = EXCLUDED."createdAt", "updatedAt" = EXCLUDED."updatedAt", "copiedAt" = now()
                   WHERE "OrganizationMember"."updatedAt" <= EXCLUDED."updatedAt""#
            )
            .statement()
            .await
            .map_err(err)?;
        }
        Ok(())
    }

    async fn upsert_users(&self, rows: &[UserRow]) -> Result<(), SyncError> {
        for chunk in rows.chunks(BATCH_SIZE) {
            let batch: Vec<UserBatchRow<'_>> = chunk
                .iter()
                .map(|r| UserBatchRow {
                    id: r.id,
                    email: r.email.as_str(),
                    user_name: r.user_name.as_str(),
                })
                .collect();
            let payload = serde_json::to_string(&batch).map_err(err)?;
            db::query!(
                r#"INSERT INTO "User" (id, email, "userName", "updatedAt", "copiedAt")
                   SELECT DISTINCT ON (r.id) r.id, r.email, r.user_name, now(), now()
                   FROM ROWS FROM(jsonb_to_recordset({payload}::jsonb) AS (
                     id bigint, email text, user_name text
                   )) WITH ORDINALITY AS r(id, email, user_name, ord)
                   ORDER BY r.id, r.ord DESC
                   ON CONFLICT (id) DO UPDATE SET email = EXCLUDED.email, "userName" = EXCLUDED."userName",
                     "updatedAt" = now(), "copiedAt" = now()"#
            )
            .statement()
            .await
            .map_err(err)?;
        }
        Ok(())
    }

    async fn ids(&self, table: IdTable) -> Result<Vec<i64>, SyncError> {
        let rows = match table {
            IdTable::Organization => {
                db::query!(r#"SELECT id FROM "Organization" ORDER BY id"#)
                    .select_as::<i64>()
                    .await
            }
            IdTable::Member => {
                db::query!(r#"SELECT id FROM "OrganizationMember" ORDER BY id"#)
                    .select_as::<i64>()
                    .await
            }
            IdTable::User => {
                db::query!(r#"SELECT id FROM "User" ORDER BY id"#)
                    .select_as::<i64>()
                    .await
            }
        };
        rows.map_err(err)
    }

    async fn referenced_user_ids(&self) -> Result<Vec<i64>, SyncError> {
        db::query!(r#"SELECT DISTINCT "userId" FROM "OrganizationMember" ORDER BY 1"#)
            .select_as::<i64>()
            .await
            .map_err(err)
    }

    async fn mark_gone(&self, table: IdTable, ids: &[i64]) -> Result<(), SyncError> {
        if ids.is_empty() {
            return Ok(());
        }
        let ids = ids.to_vec();
        let done = match table {
            IdTable::Organization => {
                db::query!(r#"UPDATE "Organization" SET "isDeleted" = 1, "copiedAt" = now() WHERE id IN ({...ids})"#).statement().await
            }
            IdTable::Member => {
                db::query!(
                    r#"UPDATE "OrganizationMember" SET "deletedAt" = COALESCE("deletedAt", now()), "copiedAt" = now()
                       WHERE id IN ({...ids})"#
                )
                .statement()
                .await
            }
            IdTable::User => db::query!(r#"DELETE FROM "User" WHERE id IN ({...ids})"#).statement().await,
        };
        done.map(|_| ()).map_err(err)
    }

    async fn mark_pull_done(&self, at_ms: i64) -> Result<(), SyncError> {
        db::query!(
            "INSERT INTO org_sync_state (name, done_ms) VALUES ('pull', {at_ms})
             ON CONFLICT (name) DO UPDATE SET done_ms = EXCLUDED.done_ms, changed_at = now()"
        )
        .statement()
        .await
        .map_err(err)?;
        Ok(())
    }
}

/// When the last pull finished (epoch ms), for the lag check on reads.
pub async fn last_pull_done_ms() -> Result<Option<i64>, SyncError> {
    let row = db::query!("SELECT done_ms FROM org_sync_state WHERE name = 'pull'")
        .select_one()
        .await
        .map_err(err)?;
    match row {
        None => Ok(None),
        Some(r) => r.try_get::<Option<i64>>("done_ms").map_err(err),
    }
}
