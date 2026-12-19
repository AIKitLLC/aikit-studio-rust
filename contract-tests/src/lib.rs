//! Black-box contract tests for the organization P1 slice.
//!
//! WHY black box over HTTP: the strangler needs proof that the new module answers like the old
//! Worker. The same test file runs against both, chosen by `BACKEND=new|old` and `BASE_URL`.
//! Each case builds its own users and orgs through a `Fixture`, so cases run in parallel and
//! never depend on a shared seed.

pub mod client;
pub mod env;
pub mod fixture;
pub mod token;
