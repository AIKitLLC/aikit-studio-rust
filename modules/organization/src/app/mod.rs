//! Use cases of the P1 slice. Each one checks access first, the way the old use cases do.

mod access;
mod get_member;
mod list_members;

pub use access::effective_role_in;
pub use get_member::get_member;
pub use list_members::list_members;
