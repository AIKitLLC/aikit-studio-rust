//! `OrgReadStore` on the Postgres read model (tables named like D1's: "Organization",
//! "OrganizationMember", "User"), through Laravel's default connection.
//!
//! Timestamps are formatted in SQL as `Date.toISOString()` does (UTC, 3 fraction digits), so
//! the wire matches the old backend without a date library here.

use laravel::db;
use organization::domain::accessible::{DescendantNode, DirectRole};
use organization::domain::lineage::OrgNode;
use organization::domain::org::OrgView;
use organization::domain::role::MemberRole;
use organization::domain::views::{MemberView, UserView};
use organization::port::{ListMembersQuery, OrgListScope, OrgReadStore, StoreError, StoredLocale};

use super::pg_org_list;

#[derive(Debug, Clone, Copy, Default)]
pub struct PgReadStore;

fn err(e: impl std::fmt::Display) -> StoreError {
    StoreError(e.to_string())
}

#[derive(db::FromRow)]
struct OrgRow {
    id: i64,
    parent_id: Option<i64>,
    status: String,
    is_deleted: i16,
    kind: String,
}

/// One org with every column the hierarchy reads return. COALESCE covers rows copied before
/// migration 3, until the next pull recopies them (that migration resets the watermark).
#[derive(db::FromRow)]
struct OrgFull {
    id: i64,
    public_id: String,
    name: String,
    slug: String,
    root_owner_id: i64,
    parent_id: Option<i64>,
    path: String,
    status: String,
    settings: Option<String>,
    is_deleted: i16,
    deleted_at: Option<String>,
    created_at: String,
    updated_at: String,
}

impl From<OrgFull> for OrgView {
    fn from(r: OrgFull) -> Self {
        OrgView {
            id: r.id,
            public_id: r.public_id,
            name: r.name,
            slug: r.slug,
            root_owner_id: r.root_owner_id,
            parent_id: r.parent_id,
            path: r.path,
            status: r.status,
            settings: r.settings,
            is_deleted: r.is_deleted != 0,
            deleted_at: r.deleted_at,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

/// Every hierarchy column of these orgs, deleted or not, timestamps as `Date.toISOString()`
/// writes them. Callers pick the ids and the order with a small query first (`ordered_ids`).
async fn full_by_ids(ids: &[i64]) -> Result<Vec<OrgView>, StoreError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let wanted = pg_org_list::pg_bigint_array(ids);
    let rows = db::query!(
        r#"SELECT id, COALESCE("publicId", '') AS public_id, COALESCE(name, '') AS name,
                  COALESCE(slug, '') AS slug, COALESCE("rootOwnerId", 0) AS root_owner_id,
                  "parentId" AS parent_id, path, status, settings, "isDeleted" AS is_deleted,
                  to_char("deletedAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS deleted_at,
                  COALESCE(to_char("createdAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'), '') AS created_at,
                  COALESCE(to_char("updatedIso" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'), '') AS updated_at
           FROM "Organization" WHERE id = ANY({wanted}::bigint[])"#
    )
    .select_as::<OrgFull>()
    .await
    .map_err(err)?;
    let mut by_id: std::collections::HashMap<i64, OrgView> =
        rows.into_iter().map(|r| (r.id, OrgView::from(r))).collect();
    Ok(ids.iter().filter_map(|id| by_id.remove(id)).collect())
}

fn ids_of(rows: Vec<db::Row>) -> Result<Vec<i64>, StoreError> {
    rows.into_iter()
        .map(|r| r.try_get::<i64>("id").map_err(err))
        .collect()
}

#[derive(db::FromRow)]
struct LocaleRow {
    locale: Option<String>,
    time_zone: Option<String>,
}

#[derive(db::FromRow)]
struct MemberRow {
    id: i64,
    organization_id: i64,
    user_id: i64,
    role: String,
    is_root_owner: bool,
    joined_at: String,
    deleted_at: Option<String>,
    created_at: String,
    updated_at: String,
    u_id: i64,
    u_email: String,
    u_user_name: String,
}

impl From<MemberRow> for MemberView {
    fn from(r: MemberRow) -> Self {
        MemberView {
            id: r.id,
            organization_id: r.organization_id,
            user_id: r.user_id,
            role: r.role,
            is_root_owner: r.is_root_owner,
            joined_at: r.joined_at,
            deleted_at: r.deleted_at,
            created_at: r.created_at,
            updated_at: r.updated_at,
            user: UserView {
                id: r.u_id,
                email: r.u_email,
                user_name: r.u_user_name,
            },
        }
    }
}

impl OrgReadStore for PgReadStore {
    async fn org_path(&self, org_id: i64) -> Result<Option<String>, StoreError> {
        db::query!(r#"SELECT path FROM "Organization" WHERE id = {org_id}"#)
            .select_one_as::<String>()
            .await
            .map_err(err)
    }

    async fn org_nodes(&self, ids: &[i64]) -> Result<Vec<OrgNode>, StoreError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids = pg_org_list::pg_bigint_array(ids);
        let rows = db::query!(
            r#"SELECT id, "parentId" AS parent_id, status, "isDeleted" AS is_deleted, kind
               FROM "Organization" WHERE id = ANY({ids}::bigint[])"#
        )
        .select_as::<OrgRow>()
        .await
        .map_err(err)?;
        Ok(rows
            .into_iter()
            .map(|r| OrgNode {
                id: r.id,
                parent_id: r.parent_id,
                status: r.status,
                is_deleted: i64::from(r.is_deleted),
                kind: r.kind,
            })
            .collect())
    }

    async fn active_memberships(
        &self,
        org_ids: &[i64],
        user_id: i64,
    ) -> Result<Vec<(i64, MemberRole)>, StoreError> {
        let org_ids = org_ids.to_vec();
        let rows = db::query!(
            r#"SELECT "organizationId" AS organization_id, role FROM "OrganizationMember"
               WHERE "organizationId" IN ({...org_ids}) AND "userId" = {user_id} AND "deletedAt" IS NULL"#
        )
        .select()
        .await
        .map_err(err)?;
        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let org: i64 = row.try_get("organization_id").map_err(err)?;
            let role: String = row.try_get("role").map_err(err)?;
            // VALID_ROLE: a legacy role grants nothing.
            if let Some(role) = MemberRole::parse(&role) {
                out.push((org, role));
            }
        }
        Ok(out)
    }

    async fn list_members(
        &self,
        q: &ListMembersQuery,
    ) -> Result<(Vec<MemberView>, u64), StoreError> {
        let org = q.organization_id;
        let role = q.role.map(|r| r.as_str().to_owned());
        // Prisma `contains` on D1, checked by ct_m13/ct_m14 on both backends (2026-12-19): ASCII
        // case-insensitive, and `%`/`_` act as wildcards (not escaped). ILIKE unescaped matches.
        let search = q.search.clone();
        let limit = q.limit as i64;
        let offset = ((q.page - 1) * q.limit) as i64;
        let rows = db::query!(
            r#"SELECT m.id, m."organizationId" AS organization_id, m."userId" AS user_id, m.role,
                      m."isRootOwner" AS is_root_owner,
                      to_char(m."joinedAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS joined_at,
                      to_char(m."deletedAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS deleted_at,
                      to_char(m."createdAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS created_at,
                      to_char(m."updatedAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS updated_at,
                      u.id AS u_id, u.email AS u_email, u."userName" AS u_user_name
               FROM "OrganizationMember" m JOIN "User" u ON u.id = m."userId"
               WHERE m."organizationId" = {org} AND m."deletedAt" IS NULL
                 AND ({role}::text IS NULL OR m.role = {role})
                 AND ({search}::text IS NULL
                      OR u."userName" ILIKE '%' || {search} || '%'
                      OR u.email ILIKE '%' || {search} || '%')
               ORDER BY m."createdAt" ASC, m.id ASC
               LIMIT {limit} OFFSET {offset}"#
        )
        .select_as::<MemberRow>()
        .await
        .map_err(err)?;
        let total = db::query!(
            r#"SELECT COUNT(*) FROM "OrganizationMember" m JOIN "User" u ON u.id = m."userId"
               WHERE m."organizationId" = {org} AND m."deletedAt" IS NULL
                 AND ({role}::text IS NULL OR m.role = {role})
                 AND ({search}::text IS NULL
                      OR u."userName" ILIKE '%' || {search} || '%'
                      OR u.email ILIKE '%' || {search} || '%')"#
        )
        .scalar::<i64>()
        .await
        .map_err(err)?
        .unwrap_or(0);
        Ok((
            rows.into_iter().map(MemberView::from).collect(),
            total.max(0) as u64,
        ))
    }

    async fn member_by_id(&self, member_id: i64) -> Result<Option<MemberView>, StoreError> {
        let row = db::query!(
            r#"SELECT m.id, m."organizationId" AS organization_id, m."userId" AS user_id, m.role,
                      m."isRootOwner" AS is_root_owner,
                      to_char(m."joinedAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS joined_at,
                      to_char(m."deletedAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS deleted_at,
                      to_char(m."createdAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS created_at,
                      to_char(m."updatedAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS updated_at,
                      u.id AS u_id, u.email AS u_email, u."userName" AS u_user_name
               FROM "OrganizationMember" m JOIN "User" u ON u.id = m."userId"
               WHERE m.id = {member_id} AND m."deletedAt" IS NULL"#
        )
        .select_one_as::<MemberRow>()
        .await
        .map_err(err)?;
        Ok(row.map(MemberView::from))
    }

    async fn org_by_id(&self, org_id: i64) -> Result<Option<OrgView>, StoreError> {
        let rows =
            db::query!(r#"SELECT id FROM "Organization" WHERE id = {org_id} AND "isDeleted" = 0"#)
                .select()
                .await
                .map_err(err)?;
        Ok(full_by_ids(&ids_of(rows)?).await?.into_iter().next())
    }

    // `=` on text compares bytes in both SQLite (BINARY) and Postgres, so the slug match is the
    // same on both sides.
    async fn org_by_slug(&self, slug: &str) -> Result<Option<OrgView>, StoreError> {
        let slug = slug.to_owned();
        let rows = db::query!(
            r#"SELECT id FROM "Organization" WHERE slug = {slug} AND "isDeleted" = 0 LIMIT 1"#
        )
        .select()
        .await
        .map_err(err)?;
        Ok(full_by_ids(&ids_of(rows)?).await?.into_iter().next())
    }

    async fn slug_taken(&self, slug: &str) -> Result<bool, StoreError> {
        let slug = slug.to_owned();
        let rows = db::query!(
            r#"SELECT id FROM "Organization" WHERE slug = {slug} AND "isDeleted" = 0 LIMIT 1"#
        )
        .select()
        .await
        .map_err(err)?;
        Ok(!rows.is_empty())
    }

    async fn org_locale_defaults(&self, org_id: i64) -> Result<Option<StoredLocale>, StoreError> {
        let row = db::query!(
            r#"SELECT "defaultLocale" AS locale, "defaultTimeZone" AS time_zone
               FROM "Organization" WHERE id = {org_id} AND "isDeleted" = 0"#
        )
        .select_one_as::<LocaleRow>()
        .await
        .map_err(err)?;
        Ok(row.map(|r| (r.locale, r.time_zone)))
    }

    // Byte order (COLLATE "C"), because D1 sorts text with SQLite's BINARY collation.
    async fn orgs_by_ids_path_order(&self, ids: &[i64]) -> Result<Vec<OrgView>, StoreError> {
        let ids = ids.to_vec();
        let rows = db::query!(
            r#"SELECT id FROM "Organization" WHERE id IN ({...ids}) AND "isDeleted" = 0
               ORDER BY path COLLATE "C" ASC, id ASC"#
        )
        .select()
        .await
        .map_err(err)?;
        full_by_ids(&ids_of(rows)?).await
    }

    async fn org_children(&self, parent_id: i64) -> Result<Vec<OrgView>, StoreError> {
        let rows = db::query!(
            r#"SELECT id FROM "Organization" WHERE "parentId" = {parent_id} AND "isDeleted" = 0
               ORDER BY name COLLATE "C" ASC, id ASC"#
        )
        .select()
        .await
        .map_err(err)?;
        full_by_ids(&ids_of(rows)?).await
    }

    // Prisma `startsWith` on D1 is a LIKE prefix; paths hold digits and "/" only, so an exact
    // prefix compare selects the same rows.
    async fn org_descendants(&self, path: &str) -> Result<Vec<OrgView>, StoreError> {
        let prefix = format!("{path}/");
        let n = prefix.chars().count() as i32;
        let rows = db::query!(
            r#"SELECT id FROM "Organization" WHERE left(path, {n}) = {prefix} AND "isDeleted" = 0
               ORDER BY path COLLATE "C" ASC, id ASC"#
        )
        .select()
        .await
        .map_err(err)?;
        full_by_ids(&ids_of(rows)?).await
    }

    async fn direct_roles(&self, user_id: i64) -> Result<Vec<DirectRole>, StoreError> {
        pg_org_list::direct_roles(user_id).await
    }

    async fn descendant_nodes(&self, paths: &[String]) -> Result<Vec<DescendantNode>, StoreError> {
        pg_org_list::descendant_nodes(paths).await
    }

    async fn list_orgs(&self, scope: &OrgListScope) -> Result<(Vec<OrgView>, u64), StoreError> {
        let (ids, total) = pg_org_list::page_ids(scope).await?;
        Ok((full_by_ids(&ids).await?, total))
    }
}
