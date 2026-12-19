//! Rows in the old Worker's local D1, through its local-only `POST /api/dev/test-sql` route
//! (exists only with APP_ENVIRONMENT=local, needs WORKER_SERVICE_TOKEN). Required columns from
//! prisma/schema.prisma at lumilink-be 7732475; publicId and updatedAt are set by the Prisma
//! client there, so raw SQL must write them.
//!
//! Run against lumilink-be 7732475 on 2026-12-19: 14/14 cases pass. ISO text timestamps are
//! read back fine by Prisma (how Prisma itself writes them on prod D1 is still unverified).
//! Boot the old Worker as its contract globalSetup does: `pnpm install`, `pnpm exec prisma
//! generate`, then createLocalD1 + startLocalWorker (secrets are its fixed test values).

use serde_json::{Value, json};

pub struct D1Fixture {
    base: String,
    token: String,
    http: reqwest::Client,
}

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";

impl D1Fixture {
    pub fn from_env() -> Self {
        Self {
            base: crate::env::var("BASE_URL"),
            token: crate::env::var("WORKER_SERVICE_TOKEN"),
            http: reqwest::Client::new(),
        }
    }

    pub async fn run(&self, sql: &str, mode: &str) -> Vec<Value> {
        let res = self
            .http
            .post(format!("{}/api/dev/test-sql", self.base))
            .bearer_auth(&self.token)
            .json(&json!({ "sql": sql, "mode": mode }))
            .send()
            .await
            .expect("test-sql");
        let body: Value = res.json().await.expect("test-sql body");
        body["data"]["results"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    async fn insert_returning_id(&self, sql: &str) -> i64 {
        let rows = self.run(&format!("{sql} RETURNING id"), "query").await;
        rows.first()
            .and_then(|r| r["id"].as_i64())
            .unwrap_or_else(|| panic!("no id from: {sql}"))
    }

    pub async fn user(&self, name: &str) -> i64 {
        let email = format!("{}@contract.test", name.to_lowercase());
        self.insert_returning_id(&format!(
            r#"INSERT INTO "User"("userName", password, email) VALUES ('{name}', 'x', '{email}')"#
        ))
        .await
    }

    pub async fn org(&self, parent: Option<i64>, owner: i64) -> i64 {
        let slug = super::unique("contract-org").to_lowercase();
        let parent_sql = parent.map_or("NULL".into(), |p| p.to_string());
        let id = self
            .insert_returning_id(&format!(
                r#"INSERT INTO "Organization"("publicId", name, slug, "rootOwnerId", "parentId", path, status, "isDeleted", kind, "updatedAt")
                   VALUES (lower(hex(randomblob(16))), '{slug}', '{slug}', {owner}, {parent_sql}, '/', 'Active', 0, 'TEAM', {NOW})"#
            ))
            .await;
        let parent_path = match parent {
            None => String::new(),
            Some(p) => {
                let rows = self
                    .run(
                        &format!(r#"SELECT path FROM "Organization" WHERE id = {p}"#),
                        "query",
                    )
                    .await;
                rows[0]["path"]
                    .as_str()
                    .unwrap_or("")
                    .trim_end_matches('/')
                    .to_owned()
            }
        };
        self.run(
            &format!(r#"UPDATE "Organization" SET path = '{parent_path}/{id}' WHERE id = {id}"#),
            "exec",
        )
        .await;
        id
    }

    pub async fn member(&self, org: i64, user: i64, role: &str) -> i64 {
        self.insert_returning_id(&format!(
            r#"INSERT INTO "OrganizationMember"("publicId", "organizationId", "userId", role, "isRootOwner", "joinedAt", "createdAt", "updatedAt")
               VALUES (lower(hex(randomblob(16))), {org}, {user}, '{role}', 0, {NOW}, {NOW}, {NOW})"#
        ))
        .await
    }
}
