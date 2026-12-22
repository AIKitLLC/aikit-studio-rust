//! Adapters to the outside world: the Postgres read model, the copier's two ends, the clock.

pub mod clock;
mod pg_org_list;
mod pg_read_store;
mod pg_sync_sink;
mod sync_source_http;

pub use pg_read_store::PgReadStore;
pub use pg_sync_sink::{PgSyncSink, last_pull_done_ms};
pub use sync_source_http::HttpSyncSource;
