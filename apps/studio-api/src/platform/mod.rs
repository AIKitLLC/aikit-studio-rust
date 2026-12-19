//! Adapters to the outside world. P1: the Postgres read model the copier fills from D1.

mod pg_read_store;

pub use pg_read_store::PgReadStore;
