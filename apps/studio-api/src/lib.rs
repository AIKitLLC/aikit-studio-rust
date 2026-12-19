//! studio-api: the Laravel for Rust side of the AI Kit Studio rewrite (strangler pattern).
//!
//! WHY this crate is thin: it only wires HTTP and Postgres to `organization`. Framework churn
//! (laravel-rust is pre-1.0) stays in `http/` and `platform/`.

mod app;
pub mod config;
mod console;
pub mod http;
pub mod platform;
pub mod routes;
pub mod testing;

pub use app::{configure, create};
