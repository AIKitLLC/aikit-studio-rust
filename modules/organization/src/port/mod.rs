//! What the use cases need from storage. P1: the Postgres read model that the copier fills
//! from D1 (ADR-001). Tests use an in-memory store.

mod read_store;

pub use read_store::{ListMembersQuery, OrgListScope, OrgReadStore, StoreError, StoredLocale};
