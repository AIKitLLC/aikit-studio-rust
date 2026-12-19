//! The read model's age. WHY: a member removed on D1 can still be read here until the copy
//! catches up. ADR-001 caps that at MAX_COPY_LAG = 60 s, measured from the last pull that
//! finished; past it, reads answer 503 instead of possibly revoked data.

pub const MAX_COPY_LAG_MS: i64 = 60_000;

/// Whether reads may be served. No finished pull yet means stale.
pub fn is_fresh(last_pull_done_ms: Option<i64>, now_ms: i64, max_lag_ms: i64) -> bool {
    last_pull_done_ms.is_some_and(|done| now_ms - done <= max_lag_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_within_the_cap_only() {
        assert!(is_fresh(Some(1_000), 61_000, MAX_COPY_LAG_MS));
        assert!(!is_fresh(Some(1_000), 61_001, MAX_COPY_LAG_MS));
        assert!(!is_fresh(None, 0, MAX_COPY_LAG_MS));
    }
}
