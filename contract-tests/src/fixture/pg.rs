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

    pub async fn org(&self, parent: Option<i64>) -> i64 {
        let id = self.id();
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
                r#"INSERT INTO "Organization"(id, "parentId", path, status, "isDeleted", kind, "updatedAt")
                   VALUES ($1, $2, $3, 'Active', 0, 'TEAM', now())"#,
                &[&id, &parent, &path],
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
