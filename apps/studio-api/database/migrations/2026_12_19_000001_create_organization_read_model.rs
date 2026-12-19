//! The P1 read model: a one-way copy of D1's Organization, OrganizationMember and User rows
//! (ADR-001). Names match D1 so the copier and the seed SQL need no mapping.
//!
//! WHY no foreign keys: the copier writes rows in batches and a User or Organization row may
//! land after the member that points at it; a foreign key would reject a correct copy.
//! Consistency is the nightly reconcile's job (ADR-001), not the schema's.
//! WHY only these columns: P1 serves the two member reads; the lineage walk needs parentId,
//! path, status, isDeleted and kind; the member list needs the user's email and userName.

use laravel::db::Transaction;

const STATEMENTS: &[&str] = &[
    r#"CREATE TABLE "Organization" (
        id BIGINT PRIMARY KEY,
        "parentId" BIGINT NULL,
        path TEXT NOT NULL,
        status TEXT NOT NULL,
        "isDeleted" SMALLINT NOT NULL DEFAULT 0,
        kind TEXT NOT NULL,
        "updatedAt" TIMESTAMPTZ(3) NOT NULL,
        "copiedAt" TIMESTAMPTZ(3) NOT NULL DEFAULT now()
    )"#,
    r#"CREATE TABLE "User" (
        id BIGINT PRIMARY KEY,
        email TEXT NOT NULL,
        "userName" TEXT NOT NULL,
        "updatedAt" TIMESTAMPTZ(3) NOT NULL,
        "copiedAt" TIMESTAMPTZ(3) NOT NULL DEFAULT now()
    )"#,
    r#"CREATE TABLE "OrganizationMember" (
        id BIGINT PRIMARY KEY,
        "organizationId" BIGINT NOT NULL,
        "userId" BIGINT NOT NULL,
        role TEXT NOT NULL,
        "isRootOwner" BOOLEAN NOT NULL DEFAULT false,
        "joinedAt" TIMESTAMPTZ(3) NOT NULL,
        "deletedAt" TIMESTAMPTZ(3) NULL,
        "createdAt" TIMESTAMPTZ(3) NOT NULL,
        "updatedAt" TIMESTAMPTZ(3) NOT NULL,
        "copiedAt" TIMESTAMPTZ(3) NOT NULL DEFAULT now()
    )"#,
    // The list reads one org's live members oldest first.
    r#"CREATE INDEX "OrganizationMember_live_by_org" ON "OrganizationMember"
        ("organizationId", "createdAt", id) WHERE "deletedAt" IS NULL"#,
    // The access check reads one user's live memberships in a few orgs.
    r#"CREATE INDEX "OrganizationMember_live_by_user" ON "OrganizationMember"
        ("userId", "organizationId") WHERE "deletedAt" IS NULL"#,
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in STATEMENTS {
        tx.query(*sql).statement().await?;
    }
    Ok(())
}
