//! Path and query parsing with the old zod rules (member-management.openapi.ts and
//! member-management.schemas.ts, 7732475). A value zod rejects becomes a 400 issue here.

use organization::domain::role::MemberRole;
use organization::port::ListMembersQuery;

use super::js_number::{js_number, positive_int};

/// One zod-style validation issue. Only `path` and `message` are kept: the parity tests check
/// the status and `success:false`, not zod's exact wording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub path: &'static str,
    pub message: &'static str,
}

const BAD_INT: &str = "Expected a positive integer";

/// `z.coerce.number().int().positive()` on a path parameter.
pub fn path_id(raw: &str, name: &'static str) -> Result<i64, Issue> {
    positive_int(raw, None).ok_or(Issue {
        path: name,
        message: BAD_INT,
    })
}

/// What `z.coerce.number()` alone (the hierarchy routes, organization.schemas.ts) hands on.
/// Measured on the old Worker (lumilink-be 7732475, 2026-12-22): "1.9" reads org 1, "0.5" is
/// not found, 9007199254740991 is not found, 9007199254740992 and up answer 500.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LooseId {
    /// The id Prisma queries with: the number cut toward zero. Zero and negatives match no row.
    Id(i64),
    /// Past `Number.MAX_SAFE_INTEGER`: Prisma throws and the old handler answers 500.
    PrismaRejects,
}

/// zod v4 refuses NaN and both infinities; `received` is how zod names the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotANumber {
    pub path: &'static str,
    pub received: &'static str,
}

const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// `z.coerce.number()` with no `.int()` or `.positive()`.
pub fn loose_id(raw: &str, name: &'static str) -> Result<LooseId, NotANumber> {
    let bad = |received| NotANumber {
        path: name,
        received,
    };
    let n = js_number(raw).ok_or(bad("NaN"))?;
    if n == f64::INFINITY {
        return Err(bad("Infinity"));
    }
    if n == f64::NEG_INFINITY {
        return Err(bad("-Infinity"));
    }
    let t = n.trunc();
    Ok(if t.abs() > MAX_SAFE {
        LooseId::PrismaRejects
    } else {
        LooseId::Id(t as i64)
    })
}

/// ListMembersQuerySchema: role enum, search string, page >= 1 (default 1),
/// 1 <= limit <= 100 (default 20). The first value of a repeated key wins.
pub fn list_query(org_id: i64, raw_query: Option<&str>) -> Result<ListMembersQuery, Vec<Issue>> {
    let pairs: Vec<(String, String)> = form_urlencoded::parse(raw_query.unwrap_or("").as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let first = |key: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };

    let mut issues = Vec::new();
    let role = match first("role") {
        None => None,
        Some(v) => MemberRole::parse(v).or_else(|| {
            issues.push(Issue {
                path: "role",
                message: "Invalid enum value",
            });
            None
        }),
    };
    let mut int = |key: &'static str, default: u64, max: Option<f64>| match first(key) {
        None => default,
        Some(v) => positive_int(v, max).map(|n| n as u64).unwrap_or_else(|| {
            issues.push(Issue {
                path: key,
                message: BAD_INT,
            });
            default
        }),
    };
    let page = int("page", 1, None);
    let limit = int("limit", 20, Some(100.0));
    if !issues.is_empty() {
        return Err(issues);
    }
    // `if (search)` in the old code: an empty search means no filter. Lower-cased as there.
    let search = first("search")
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    Ok(ListMembersQuery {
        organization_id: org_id,
        role,
        search,
        page,
        limit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_coercion() {
        let q = list_query(7, None).unwrap();
        assert_eq!((q.page, q.limit, q.role, q.search), (1, 20, None, None));
        let q = list_query(7, Some("page=2&limit=100&role=ADMIN&search=Ann%20B")).unwrap();
        assert_eq!(
            (q.page, q.limit, q.role, q.search.as_deref()),
            (2, 100, Some(MemberRole::Admin), Some("ann b"))
        );
        assert_eq!(list_query(7, Some("search=")).unwrap().search, None);
    }

    #[test]
    fn rejects_what_zod_rejects() {
        for bad in [
            "limit=0",
            "limit=101",
            "page=0",
            "page=1.5",
            "page=",
            "role=OWNERS",
            "role=owner",
            "limit=abc",
        ] {
            assert!(list_query(7, Some(bad)).is_err(), "{bad} should be a 400");
        }
        assert_eq!(path_id("12", "orgId"), Ok(12));
        assert!(path_id("abc", "orgId").is_err());
        assert!(path_id("0", "orgId").is_err());
    }

    #[test]
    fn loose_id_matches_the_old_worker() {
        assert_eq!(loose_id("12", "id"), Ok(LooseId::Id(12)));
        assert_eq!(loose_id("-3", "id"), Ok(LooseId::Id(-3)));
        assert_eq!(loose_id("1.9", "id"), Ok(LooseId::Id(1)));
        assert_eq!(loose_id("0.5", "id"), Ok(LooseId::Id(0)));
        assert_eq!(loose_id("0x1", "id"), Ok(LooseId::Id(1)));
        assert_eq!(loose_id("4294967296", "id"), Ok(LooseId::Id(4_294_967_296)));
        assert_eq!(
            loose_id("9007199254740991", "id"),
            Ok(LooseId::Id(9_007_199_254_740_991))
        );
        assert_eq!(
            loose_id("9007199254740992", "id"),
            Ok(LooseId::PrismaRejects)
        );
        assert_eq!(loose_id("1e16", "id"), Ok(LooseId::PrismaRejects));
        let received = |raw| loose_id(raw, "id").unwrap_err().received;
        assert_eq!(received("abc"), "NaN");
        assert_eq!(received("1e400"), "Infinity");
        assert_eq!(received("-Infinity"), "-Infinity");
    }
}
