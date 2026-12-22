//! `SyncSink` on the Postgres read model. Upserts are idempotent and never move a row back in
//! time: an update applies only when the incoming updatedAt is not older than the stored one.
//! WHY row by row: batches are at most 500 rows and each statement is idempotent, so a failed
//! batch is simply read again on the next pull (the watermark is saved after the batch).

use laravel::db;
use organization::sync::{
    ChangeTable, IdTable, MemberRow, OrgRow, SyncError, SyncSink, UserRow, Watermark,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct PgSyncSink;

fn err(e: impl std::fmt::Display) -> SyncError {
    SyncError(e.to_string())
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
        for r in rows {
            let (id, parent, path, status, deleted, kind, ms) = (
                r.id,
                r.parent_id,
                r.path.as_str(),
                r.status.as_str(),
                r.is_deleted as i16,
                r.kind.as_str(),
                r.updated_ms,
            );
            let (public_id, name, slug, owner, settings) = (
                r.public_id.as_str(),
                r.name.as_str(),
                r.slug.as_str(),
                r.root_owner_id,
                r.settings.as_deref(),
            );
            let (deleted_at, created_at, updated_at) = (
                r.deleted_at.as_deref(),
                r.created_at.as_str(),
                r.updated_at.as_str(),
            );
            let (locale, time_zone) = (r.default_locale.as_deref(), r.default_time_zone.as_deref());
            let created_raw = r.created_at_raw.as_deref();
            // "updatedAt" keeps the watermark ms (julianday-normalized); "updatedIso" is the
            // wire value, as the Worker formatted it.
            db::query!(
                r#"INSERT INTO "Organization" (id, "parentId", path, status, "isDeleted", kind, "updatedAt",
                     "publicId", name, slug, "rootOwnerId", settings, "deletedAt", "createdAt", "updatedIso", "defaultLocale", "defaultTimeZone", "createdAtRaw", "copiedAt")
                   VALUES ({id}, {parent}, {path}, {status}, {deleted}, {kind}, to_timestamp({ms}::double precision / 1000),
                     {public_id}, {name}, {slug}, {owner}, {settings}, {deleted_at}::timestamptz,
                     {created_at}::timestamptz, {updated_at}::timestamptz, {locale}, {time_zone}, {created_raw}, now())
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
        for r in rows {
            let (id, org, user, role, root) = (
                r.id,
                r.organization_id,
                r.user_id,
                r.role.as_str(),
                r.is_root_owner,
            );
            let (joined, deleted, created, updated) = (
                r.joined_at.as_str(),
                r.deleted_at.as_deref(),
                r.created_at.as_str(),
                r.updated_at.as_str(),
            );
            db::query!(
                r#"INSERT INTO "OrganizationMember" (id, "organizationId", "userId", role, "isRootOwner", "joinedAt",
                     "deletedAt", "createdAt", "updatedAt", "copiedAt")
                   VALUES ({id}, {org}, {user}, {role}, {root}, {joined}::timestamptz, {deleted}::timestamptz,
                     {created}::timestamptz, {updated}::timestamptz, now())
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
        for r in rows {
            let (id, email, name) = (r.id, r.email.as_str(), r.user_name.as_str());
            db::query!(
                r#"INSERT INTO "User" (id, email, "userName", "updatedAt", "copiedAt") VALUES ({id}, {email}, {name}, now(), now())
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
