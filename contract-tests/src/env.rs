//! Settings from the environment. Nothing here has a default secret.

pub fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name} to run the contract tests"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// The Laravel for Rust module on the Postgres read model.
    New,
    /// The Hono Worker on local D1 (`wrangler dev --local`).
    Old,
}

pub fn backend() -> Backend {
    match std::env::var("BACKEND").as_deref() {
        Ok("old") => Backend::Old,
        _ => Backend::New,
    }
}
