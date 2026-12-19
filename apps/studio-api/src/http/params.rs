//! Path and query parsing with the old zod rules (member-management.openapi.ts and
//! member-management.schemas.ts, 7732475). A value zod rejects becomes a 400 issue here.

use organization::domain::role::MemberRole;
use organization::port::ListMembersQuery;

use super::js_number::positive_int;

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
}
