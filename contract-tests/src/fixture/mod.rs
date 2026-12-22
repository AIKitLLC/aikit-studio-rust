//! Builds the rows a case needs, on whichever backend runs.
//!
//! WHY a fixture per backend and not one seed file: the new module reads the Postgres read
//! model, the old Worker reads D1, and their required columns differ (D1 also needs publicId,
//! name, slug, password...). The cases only speak this small API.

mod d1;
mod pg;

use std::sync::atomic::{AtomicU64, Ordering};

pub use d1::D1Fixture;
pub use pg::PgFixture;

use crate::env::{Backend, backend};

static SEQ: AtomicU64 = AtomicU64::new(0);

/// A name no other case or run uses. Mixed case on purpose: the search case needs it.
pub fn unique(hint: &str) -> String {
    let run = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        % 1_000_000_000;
    format!("{hint}{run}x{}", SEQ.fetch_add(1, Ordering::Relaxed))
}

pub enum Fixture {
    Pg(PgFixture),
    D1(D1Fixture),
}

impl Fixture {
    pub async fn from_env() -> Self {
        match backend() {
            Backend::New => Self::Pg(PgFixture::connect().await),
            Backend::Old => Self::D1(D1Fixture::from_env()),
        }
    }

    /// A user; returns (id, userName). Email is the userName lower-cased @contract.test.
    pub async fn user(&self, hint: &str) -> (i64, String) {
        let name = unique(hint);
        let id = match self {
            Self::Pg(f) => f.user(&name).await,
            Self::D1(f) => f.user(&name).await,
        };
        (id, name)
    }

    /// An Active TEAM org under `parent`, rooted at `owner`.
    pub async fn org(&self, parent: Option<i64>, owner: i64) -> i64 {
        match self {
            Self::Pg(f) => f.org(parent, owner).await,
            Self::D1(f) => f.org(parent, owner).await,
        }
    }

    pub async fn set_org_status(&self, org: i64, status: &str) {
        let sql = format!(r#"UPDATE "Organization" SET status = '{status}' WHERE id = {org}"#);
        self.exec(&sql).await;
    }

    pub async fn set_org_name(&self, org: i64, name: &str) {
        let name = quote(name);
        self.exec(&format!(
            r#"UPDATE "Organization" SET name = {name} WHERE id = {org}"#
        ))
        .await;
    }

    pub async fn set_org_slug(&self, org: i64, slug: &str) {
        let slug = quote(slug);
        self.exec(&format!(
            r#"UPDATE "Organization" SET slug = {slug} WHERE id = {org}"#
        ))
        .await;
    }

    /// The stored defaultLocale and defaultTimeZone, NULL for `None`.
    pub async fn set_org_locale(&self, org: i64, locale: Option<&str>, time_zone: Option<&str>) {
        let (l, t) = (
            locale.map_or("NULL".into(), quote),
            time_zone.map_or("NULL".into(), quote),
        );
        self.exec(&format!(
            r#"UPDATE "Organization" SET "defaultLocale" = {l}, "defaultTimeZone" = {t} WHERE id = {org}"#
        ))
        .await;
    }

    /// The raw `settings` text, or NULL.
    pub async fn set_org_settings(&self, org: i64, raw: Option<&str>) {
        let v = raw.map_or("NULL".into(), quote);
        self.exec(&format!(
            r#"UPDATE "Organization" SET settings = {v} WHERE id = {org}"#
        ))
        .await;
    }

    /// `kind` (TEAM, AGENT, SYSTEM...).
    pub async fn set_org_kind(&self, org: i64, kind: &str) {
        let kind = quote(kind);
        self.exec(&format!(
            r#"UPDATE "Organization" SET kind = {kind} WHERE id = {org}"#
        ))
        .await;
    }

    /// The stored createdAt text, in either of D1's two forms ("2026-11-07 16:49:23" or
    /// "2026-11-06T23:44:16.342+00:00"). The read copy keeps the parsed time and the text.
    pub async fn set_org_created(&self, org: i64, raw: &str) {
        let v = quote(raw);
        let sql = match self {
            Self::Pg(_) => format!(
                r#"UPDATE "Organization" SET "createdAt" = ({v}::timestamp AT TIME ZONE 'UTC'),
                     "createdAtRaw" = {v} WHERE id = {org}"#
            ),
            Self::D1(_) => {
                format!(r#"UPDATE "Organization" SET "createdAt" = {v} WHERE id = {org}"#)
            }
        };
        self.exec(&sql).await;
    }

    /// Soft delete, as softDeleteOrganization writes it.
    pub async fn delete_org(&self, org: i64) {
        let now = match self {
            Self::Pg(_) => "now()",
            Self::D1(_) => "strftime('%Y-%m-%dT%H:%M:%fZ','now')",
        };
        self.exec(&format!(
            r#"UPDATE "Organization" SET "isDeleted" = 1, "deletedAt" = {now} WHERE id = {org}"#
        ))
        .await;
    }

    pub async fn member(&self, org: i64, user: i64, role: &str) -> i64 {
        match self {
            Self::Pg(f) => f.member(org, user, role).await,
            Self::D1(f) => f.member(org, user, role).await,
        }
    }

    pub async fn remove_member(&self, member: i64) {
        let now = match self {
            Self::Pg(_) => "now()",
            Self::D1(_) => "strftime('%Y-%m-%dT%H:%M:%fZ','now')",
        };
        self.exec(&format!(
            r#"UPDATE "OrganizationMember" SET "deletedAt" = {now} WHERE id = {member}"#
        ))
        .await;
    }

    pub async fn exec(&self, sql: &str) {
        match self {
            Self::Pg(f) => f.exec(sql).await,
            Self::D1(f) => {
                f.run(sql, "exec").await;
            }
        }
    }
}

/// A SQL string literal; both SQLite and Postgres double a quote inside one.
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
