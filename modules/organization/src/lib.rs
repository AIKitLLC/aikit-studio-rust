//! Organization module, P1 slice: the member reads (list members, get member).
//!
//! WHY this crate has no web framework: the old backend's rules (role inheritance, the
//! ORG-HR-04 fail-closed 404) must survive framework upgrades. Laravel for Rust is pre-1.0,
//! so the HTTP adapter lives in `apps/studio-api` and calls in here.
//!
//! Layout follows the Studio hexagonal rule: `domain` (core rules), `app` (use cases),
//! `port` (what the use cases need from storage). Adapters live outside this crate.

pub mod app;
pub mod domain;
pub mod port;
pub mod sync;
