//! Rows in the new module's Postgres read model (DATABASE_URL), as the copier would write them.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicI64, Ordering};

use tokio_postgres::{Client, NoTls};

pub struct PgFixture {
    db: Client,
}

/// One id counter for the whole test process: every case shares it, so two cases that start
/// in the same millisecond never pick the same id.
fn next_id() -> i64 {
    static NEXT: OnceLock<AtomicI64> = OnceLock::new();
    NEXT.get_or_init(|| {
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        AtomicI64::new((ms % 1_000_000_000) * 1_000 + 1_000_000_000_000)
    })
    .fetch_add(1, Ordering::Relaxed)
}

impl PgFixture {
    pub async fn connect() -> Self {
        let (db, conn) = tokio_postgres::connect(&crate::env::var("DATABASE_URL"), NoTls)
            .await
            .expect("connect DATABASE_URL");
        tokio::spawn(conn);
        // The new module answers 503 when the copy is older than 60 s (ADR-001). These cases
        // write rows directly, as the copier would, so they also stamp a fresh pull.
        db.batch_execute(
            "INSERT INTO org_sync_state (name, done_ms) VALUES ('pull', (extract(epoch from now()) * 1000)::bigint)
             ON CONFLICT (name) DO UPDATE SET done_ms = EXCLUDED.done_ms",
        )
        .await
        .expect("stamp a fresh pull");
        Self { db }
    }

    fn id(&self) -> i64 {
        next_id()
    }

    pub async fn exec(&self, sql: &str) {
        self.db
            .batch_execute(sql)
            .await
            .unwrap_or_else(|e| panic!("{sql}: {e}"));
    }

    pub async fn user(&self, name: &str) -> i64 {
        let id = self.id();
        let email = format!("{}@contract.test", name.to_lowercase());
        self.db
            .execute(r#"INSERT INTO "User"(id, email, "userName", "updatedAt") VALUES ($1, $2, $3, now())"#, &[&id, &email, &name])
            .await
            .expect("insert user");
        id
    }

    /// The columns the copier writes since migration 3 (W1): name and slug are unique per run,
    /// as on D1; the timestamps are the copier's ISO values.
    pub async fn org(&self, parent: Option<i64>, owner: i64) -> i64 {
        let id = self.id();
        let slug = super::unique("contract-org").to_lowercase();
        let path = match parent {
            None => format!("/{id}"),
            Some(p) => {
                let row = self
                    .db
                    .query_one(r#"SELECT path FROM "Organization" WHERE id = $1"#, &[&p])
                    .await
                    .expect("parent");
                format!("{}/{id}", row.get::<_, String>(0))
            }
        };
        self.db
            .execute(
                r#"INSERT INTO "Organization"(id, "parentId", path, status, "isDeleted", kind, "updatedAt",
                       "publicId", name, slug, "rootOwnerId", "createdAt", "updatedIso", "createdAtRaw")
                   VALUES ($1, $2, $3, 'Active', 0, 'TEAM', now(),
                       md5(random()::text), $4, $4, $5, clock_timestamp(), clock_timestamp(),
                       to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS'))"#,
                &[&id, &parent, &path, &slug, &owner],
            )
            .await
            .expect("insert org");
        id
    }

    pub async fn member(&self, org: i64, user: i64, role: &str) -> i64 {
        let id = self.id();
        self.db
            .execute(
                r#"INSERT INTO "OrganizationMember"(id, "organizationId", "userId", role, "isRootOwner", "joinedAt", "createdAt", "updatedAt")
                   VALUES ($1, $2, $3, $4, false, clock_timestamp(), clock_timestamp(), clock_timestamp())"#,
                &[&id, &org, &user, &role],
            )
            .await
            .expect("insert member");
        id
    }
}
