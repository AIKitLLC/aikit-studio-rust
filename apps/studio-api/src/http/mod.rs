//! HTTP adapter. Everything here copies what the old Hono routes send, byte for byte where a
//! client could notice (status, body keys, error codes).

pub mod auth;
pub mod error;
pub mod freshness;
pub mod handlers;
pub mod js_number;
pub mod org_list_query;
pub mod org_settings;
pub mod params;
pub mod wire;
pub mod zod;
