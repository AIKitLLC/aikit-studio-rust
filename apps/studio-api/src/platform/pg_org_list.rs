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
//! - `laravel-rust-database` 0.4.0 `Value` has no native array variant, so `i64` id lists are
//!   formatted as a PostgreSQL `bigint[]` literal (`{1,2,3}` or `{}`) and bound for
//!   `id = ANY({ids}::bigint[])`: empty lists need no special SQL, and one prepared statement
//!   serves every list length. String `paths` stay JSONB via `jsonb_array_elements_text` so
//!   arbitrary strings never need hand-escaped Postgres array quoting.

use std::fmt::Write as _;

use laravel::db;
use organization::domain::accessible::{DescendantNode, DirectRole};
use organization::domain::role::MemberRole;
use organization::port::{OrgListScope, StoreError};

fn err(e: impl std::fmt::Display) -> StoreError {
    StoreError(e.to_string())
}

/// Formats `ids` as a PostgreSQL `bigint[]` text literal (`"{}"`, `"{1,2,3}"`).
pub(super) fn pg_bigint_array(ids: &[i64]) -> String {
    let mut out = String::with_capacity(2 + ids.len() * 4);
    out.push('{');
    for (i, id) in ids.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{id}");
    }
    out.push('}');
    out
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
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let paths = serde_json::to_string(paths).map_err(err)?;
    // `path LIKE ap.path || '/%'` on D1. Under byte order (COLLATE "C"), `'/'` (0x2F) and
    // `'0'` (0x30) are consecutive bytes, so `>= ap.path || '/' AND < ap.path || '0'` matches
    // the exact same prefix and lets Postgres use `"Organization_path_c"` via the JOIN.
    let rows = db::query!(
        r#"SELECT DISTINCT o.id, o."parentId" AS parent_id, o.status, o."isDeleted" AS is_deleted
           FROM jsonb_array_elements_text({paths}::jsonb) AS ap(path)
           JOIN "Organization" o
             ON o.path COLLATE "C" >= ap.path || '/'
            AND o.path COLLATE "C" < ap.path || '0'
           WHERE o.kind <> 'SYSTEM'"#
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
    let accessible = pg_bigint_array(&s.accessible);
    let user_id = s.user_id;
    let status = s.status.map(str::to_owned);
    let search = s.search.clone();
    let has_parent = s.parent.is_some();
    let parent_id = s.parent.flatten();
    let (root_only, include_deleted) = (s.root_only, s.include_deleted);
    let (limit, offset) = (s.limit, s.offset);
    let rows = db::query!(
        r#"SELECT o.id, COUNT(*) OVER() AS total_count FROM "Organization" o
           WHERE o.kind NOT IN ('AGENT', 'SYSTEM')
             AND (o.id = ANY({accessible}::bigint[])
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
    let total = if let Some(first) = rows.first() {
        first.try_get::<i64>("total_count").map_err(err)?
    } else if offset > 0 || limit == Some(0) {
        // Past the end (or LIMIT 0), the window returns no row, so fetch the exact total.
        db::query!(
            r#"SELECT COUNT(*) FROM "Organization" o
               WHERE o.kind NOT IN ('AGENT', 'SYSTEM')
                 AND (o.id = ANY({accessible}::bigint[])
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
        .unwrap_or(0)
    } else {
        0
    };
    let ids = rows
        .into_iter()
        .map(|r| r.try_get::<i64>("id").map_err(err))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((ids, total.max(0) as u64))
}

#[cfg(test)]
mod tests {
    use super::pg_bigint_array;

    #[test]
    fn formats_bigint_arrays_for_postgres() {
        assert_eq!(pg_bigint_array(&[]), "{}");
        assert_eq!(pg_bigint_array(&[42]), "{42}");
        assert_eq!(
            pg_bigint_array(&[i64::MIN, -1, 0, 1, i64::MAX]),
            "{-9223372036854775808,-1,0,1,9223372036854775807}"
        );
    }
}
