//! The Postgres side of GET /organizations: findAccessibleUserOrgRoles' two queries and
//! getOrganizations' scoped page and count (lumilink-be 7732475).
//!
//! WHY each SQL choice, against D1 (SQLite):
//! - Order: `createdAt DESC` on D1's text. Prod keeps two text forms, so the copy keeps the
//!   raw text ("createdAtRaw", migration 5) and compares it byte by byte (COLLATE "C").
//!   Ties come back in rowid order on D1 (measured 2026-12-22), hence `id ASC` second.
//! - Search: SQLite's LIKE folds A-Z only; ILIKE would fold every letter. Both sides are
//!   lowered with `translate` over A-Z instead, and the pattern arrives escaped and lowered.
//! - The LIKE escape is written chr(92) (a backslash), which the query macro reads plainly.
//! - Id lists travel as one JSON text, as the old code sends them through `json_each`, so an
//!   empty list needs no special SQL.

use laravel::db;
use organization::domain::accessible::{DescendantNode, DirectRole};
use organization::domain::role::MemberRole;
use organization::port::{OrgListScope, StoreError};

fn err(e: impl std::fmt::Display) -> StoreError {
    StoreError(e.to_string())
}

#[derive(db::FromRow)]
struct DirectRow {
    organization_id: i64,
    role: String,
    parent_id: Option<i64>,
    path: String,
}

#[derive(db::FromRow)]
struct NodeRow {
    id: i64,
    parent_id: Option<i64>,
    status: String,
    is_deleted: i16,
}

pub async fn direct_roles(user_id: i64) -> Result<Vec<DirectRole>, StoreError> {
    let rows = db::query!(
        r#"SELECT m."organizationId" AS organization_id, m.role, o."parentId" AS parent_id, o.path
           FROM "OrganizationMember" m JOIN "Organization" o ON o.id = m."organizationId"
           WHERE m."userId" = {user_id} AND m."deletedAt" IS NULL
             AND o."isDeleted" = 0 AND o.status = 'Active' AND o.kind <> 'SYSTEM'"#
    )
    .select_as::<DirectRow>()
    .await
    .map_err(err)?;
    // VALID_ROLE: a legacy role grants nothing.
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            Some(DirectRole {
                organization_id: r.organization_id,
                role: MemberRole::parse(&r.role)?,
                parent_id: r.parent_id,
                path: r.path,
            })
        })
        .collect())
}

pub async fn descendant_nodes(paths: &[String]) -> Result<Vec<DescendantNode>, StoreError> {
    let paths = serde_json::to_string(paths).map_err(err)?;
    // `path LIKE ap.path || '/%'` on D1; admin paths hold digits and "/" only, so a byte
    // prefix compare selects the same rows.
    let rows = db::query!(
        r#"SELECT DISTINCT o.id, o."parentId" AS parent_id, o.status, o."isDeleted" AS is_deleted
           FROM "Organization" o
           WHERE o.kind <> 'SYSTEM'
             AND EXISTS (SELECT 1 FROM jsonb_array_elements_text({paths}::jsonb) AS ap(path)
                         WHERE starts_with(o.path, ap.path || '/'))"#
    )
    .select_as::<NodeRow>()
    .await
    .map_err(err)?;
    Ok(rows
        .into_iter()
        .map(|r| DescendantNode {
            id: r.id,
            parent_id: r.parent_id,
            status: r.status,
            is_deleted: i64::from(r.is_deleted),
        })
        .collect())
}

/// The ids of one page, in list order, and the total that matches.
pub async fn page_ids(s: &OrgListScope) -> Result<(Vec<i64>, u64), StoreError> {
    let accessible = serde_json::to_string(&s.accessible).map_err(err)?;
    let user_id = s.user_id;
    let status = s.status.map(str::to_owned);
    let search = s.search.clone();
    let has_parent = s.parent.is_some();
    let parent_id = s.parent.flatten();
    let (root_only, include_deleted) = (s.root_only, s.include_deleted);
    let (limit, offset) = (s.limit, s.offset);
    let rows = db::query!(
        r#"SELECT o.id FROM "Organization" o
           WHERE o.kind NOT IN ('AGENT', 'SYSTEM')
             AND (o.id IN (SELECT (jsonb_array_elements_text({accessible}::jsonb))::bigint)
                  OR EXISTS (SELECT 1 FROM "OrganizationMember" om
                             WHERE om."organizationId" = o.id AND om."userId" = {user_id}
                               AND om."deletedAt" IS NULL))
             AND ({include_deleted}::boolean OR o."isDeleted" = 0)
             AND ({status}::text IS NULL OR o.status = {status}::text)
             AND (NOT {has_parent}::boolean OR o."parentId" = {parent_id}::bigint)
             AND (NOT {root_only}::boolean OR o."parentId" IS NULL)
             AND ({search}::text IS NULL
                  OR translate(o.name, 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz')
                     LIKE {search}::text ESCAPE chr(92)
                  OR translate(o.slug, 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz')
                     LIKE {search}::text ESCAPE chr(92))
           ORDER BY o."createdAtRaw" COLLATE "C" DESC NULLS LAST, o.id ASC
           LIMIT {limit}::bigint OFFSET {offset}::bigint"#
    )
    .select()
    .await
    .map_err(err)?;
    let ids = rows
        .into_iter()
        .map(|r| r.try_get::<i64>("id").map_err(err))
        .collect::<Result<Vec<_>, _>>()?;
    let total = db::query!(
        r#"SELECT COUNT(*) FROM "Organization" o
           WHERE o.kind NOT IN ('AGENT', 'SYSTEM')
             AND (o.id IN (SELECT (jsonb_array_elements_text({accessible}::jsonb))::bigint)
                  OR EXISTS (SELECT 1 FROM "OrganizationMember" om
                             WHERE om."organizationId" = o.id AND om."userId" = {user_id}
                               AND om."deletedAt" IS NULL))
             AND ({include_deleted}::boolean OR o."isDeleted" = 0)
             AND ({status}::text IS NULL OR o.status = {status}::text)
             AND (NOT {has_parent}::boolean OR o."parentId" = {parent_id}::bigint)
             AND (NOT {root_only}::boolean OR o."parentId" IS NULL)
             AND ({search}::text IS NULL
                  OR translate(o.name, 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz')
                     LIKE {search}::text ESCAPE chr(92)
                  OR translate(o.slug, 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz')
                     LIKE {search}::text ESCAPE chr(92))"#
    )
    .scalar::<i64>()
    .await
    .map_err(err)?
    .unwrap_or(0);
    Ok((ids, total.max(0) as u64))
}
