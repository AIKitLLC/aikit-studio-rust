//! Path and query parsing with the old zod rules (member-management.schemas.ts and
//! organization.schemas.ts, 7732475). A value zod refuses becomes a `ZodIssue` here; the
//! checks themselves live in `zod.rs`.
//!
//! WHY the query is parsed apart from the path: the old Worker validates the query first and
//! answers 400 on it before it looks at the path (measured 2026-12-22), so handlers need the
//! two results separately to keep that order.

use organization::domain::role::MemberRole;
use organization::port::ListMembersQuery;

use super::zod::{ZodIssue, coerce_number, coerce_positive_int};

/// `z.coerce.number().int().positive()` on a path parameter.
pub fn path_id(raw: &str, name: &'static str) -> Result<i64, Vec<ZodIssue>> {
    coerce_positive_int(Some(raw), name, None)
}

/// Both path ids of a route, every issue reported, first id first (as zod walks the object).
pub fn path_ids(
    a: (&str, &'static str),
    b: (&str, &'static str),
) -> Result<(i64, i64), Vec<ZodIssue>> {
    match (path_id(a.0, a.1), path_id(b.0, b.1)) {
        (Ok(x), Ok(y)) => Ok((x, y)),
        (x, y) => Err([x.err(), y.err()].into_iter().flatten().flatten().collect()),
    }
}

/// What `z.coerce.number()` alone (the hierarchy routes, organization.schemas.ts) hands on.
/// Measured on the old Worker (lumilink-be 7732475, 2026-12-22): "1.9" reads org 1, "0.5" is
/// not found, 9007199254740991 is not found, 9007199254740992 and up answer 500.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LooseId {
    /// The id Prisma queries with: the number cut toward zero. Zero and negatives match no row.
    /// `whole` is false when the value had a fraction: a use case that passes the raw value on
    /// to a raw-SQL query (the role lookup) then matches nothing there.
    Id { id: i64, whole: bool },
    /// Past `Number.MAX_SAFE_INTEGER`: Prisma throws and the old handler answers 500.
    PrismaRejects,
}

const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// `z.coerce.number()` with no `.int()` or `.positive()`.
pub fn loose_id(raw: &str, name: &'static str) -> Result<LooseId, ZodIssue> {
    let n = coerce_number(Some(raw), name)?;
    let t = n.trunc();
    Ok(if t.abs() > MAX_SAFE {
        LooseId::PrismaRejects
    } else {
        LooseId::Id {
            id: t as i64,
            whole: t == n,
        }
    })
}

/// The member list filter, before the org id is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberFilter {
    pub role: Option<MemberRole>,
    pub search: Option<String>,
    pub page: u64,
    pub limit: u64,
}

impl MemberFilter {
    pub fn for_org(self, organization_id: i64) -> ListMembersQuery {
        ListMembersQuery {
            organization_id,
            role: self.role,
            search: self.search,
            page: self.page,
            limit: self.limit,
        }
    }
}

/// One query key as Hono hands it to zod: absent, one value, or an array when repeated.
enum Raw<'a> {
    Absent,
    One(&'a str),
    Many,
}

/// The check-slug query: `slug: z.string().min(1)`, required.
pub fn slug_query(raw_query: Option<&str>) -> Result<String, ZodIssue> {
    let path = "slug";
    let pairs = form_urlencoded::parse(raw_query.unwrap_or("").as_bytes());
    let mut values = pairs
        .filter(|(k, _)| k == path)
        .map(|(_, v)| v.into_owned());
    match (values.next(), values.next()) {
        (None, _) => Err(ZodIssue::NotAString {
            path,
            received: "undefined",
        }),
        (Some(_), Some(_)) => Err(ZodIssue::NotAString {
            path,
            received: "array",
        }),
        // zod counts UTF-16 units; one unit or more is the same as one char or more.
        (Some(v), None) if v.is_empty() => Err(ZodIssue::StringTooShort { path, min: 1 }),
        (Some(v), None) => Ok(v),
    }
}

/// ListMembersQuerySchema: role enum, search string, page >= 1 (default 1),
/// 1 <= limit <= 100 (default 20). Issues come in the schema's key order.
pub fn list_query(raw_query: Option<&str>) -> Result<MemberFilter, Vec<ZodIssue>> {
    let pairs: Vec<(String, String)> = form_urlencoded::parse(raw_query.unwrap_or("").as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let get = |key: &str| {
        let mut values = pairs.iter().filter(|(k, _)| k == key).map(|(_, v)| v);
        match (values.next(), values.next()) {
            (None, _) => Raw::Absent,
            (Some(v), None) => Raw::One(v.as_str()),
            (Some(_), Some(_)) => Raw::Many,
        }
    };

    let mut issues = Vec::new();
    let role = match get("role") {
        Raw::Absent => None,
        Raw::One(v) => MemberRole::parse(v),
        Raw::Many => None,
    };
    if !matches!(get("role"), Raw::Absent) && role.is_none() {
        issues.push(ZodIssue::NotARole { path: "role" });
    }
    let search = match get("search") {
        Raw::Absent => None,
        Raw::One(v) => Some(v),
        Raw::Many => {
            issues.push(ZodIssue::NotAString {
                path: "search",
                received: "array",
            });
            None
        }
    };
    let mut int = |key: &'static str, default: u64, max: Option<u32>| {
        let raw = match get(key) {
            Raw::Absent => return default,
            Raw::One(v) => Some(v),
            Raw::Many => None,
        };
        coerce_positive_int(raw, key, max)
            .map(|n| n as u64)
            .unwrap_or_else(|mut found| {
                issues.append(&mut found);
                default
            })
    };
    let page = int("page", 1, None);
    let limit = int("limit", 20, Some(100));
    if !issues.is_empty() {
        return Err(issues);
    }
    // `if (search)` in the old code: an empty search means no filter. Lower-cased as there.
    let search = search.filter(|s| !s.is_empty()).map(str::to_lowercase);
    Ok(MemberFilter {
        role,
        search,
        page,
        limit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(r: Result<MemberFilter, Vec<ZodIssue>>) -> Vec<String> {
        r.unwrap_err().iter().map(|i| format!("{i:?}")).collect()
    }

    #[test]
    fn defaults_and_coercion() {
        let q = list_query(None).unwrap();
        assert_eq!((q.page, q.limit, q.role, q.search), (1, 20, None, None));
        let q = list_query(Some("page=2&limit=100&role=ADMIN&search=Ann%20B")).unwrap();
        assert_eq!(
            (q.page, q.limit, q.role, q.search.as_deref()),
            (2, 100, Some(MemberRole::Admin), Some("ann b"))
        );
        assert_eq!(list_query(Some("search=")).unwrap().search, None);
    }

    #[test]
    fn rejects_what_the_old_worker_rejects() {
        for bad in [
            "limit=0",
            "limit=101",
            "page=0",
            "page=1.5",
            "page=",
            "role=OWNERS",
            "role=owner",
            "role=",
            "limit=abc",
            "page=2&page=3",
            "role=ADMIN&role=ADMIN",
            "search=a&search=b",
        ] {
            assert!(list_query(Some(bad)).is_err(), "{bad} should be a 400");
        }
        // Schema order, every field reported: role, then page, then limit.
        let issues = paths(list_query(Some("limit=101&page=0&role=x")));
        assert!(issues[0].contains("NotARole"));
        assert!(issues[1].contains("NotPositive"));
        assert!(issues[2].contains("AboveMax"));
        assert_eq!(path_id("12", "orgId"), Ok(12));
        assert!(path_id("0", "orgId").is_err());
        assert_eq!(
            path_ids(("abc", "orgId"), ("xyz", "memberId"))
                .unwrap_err()
                .len(),
            2
        );
    }

    #[test]
    fn slug_query_matches_the_old_worker() {
        assert_eq!(slug_query(Some("slug=a%20b")), Ok("a b".into()));
        assert_eq!(slug_query(Some("slug=%20")), Ok(" ".into()));
        let got = |q| slug_query(q).unwrap_err();
        assert!(matches!(
            got(None),
            ZodIssue::NotAString {
                received: "undefined",
                ..
            }
        ));
        assert!(matches!(
            got(Some("slug=a&slug=b")),
            ZodIssue::NotAString {
                received: "array",
                ..
            }
        ));
        assert!(matches!(
            got(Some("slug=")),
            ZodIssue::StringTooShort { min: 1, .. }
        ));
    }

    #[test]
    fn loose_id_matches_the_old_worker() {
        assert_eq!(
            loose_id("12", "id"),
            Ok(LooseId::Id {
                id: 12,
                whole: true
            })
        );
        assert_eq!(
            loose_id("-3", "id"),
            Ok(LooseId::Id {
                id: -3,
                whole: true
            })
        );
        assert_eq!(
            loose_id("1.9", "id"),
            Ok(LooseId::Id {
                id: 1,
                whole: false
            })
        );
        assert_eq!(
            loose_id("0.5", "id"),
            Ok(LooseId::Id {
                id: 0,
                whole: false
            })
        );
        assert_eq!(
            loose_id("0x1", "id"),
            Ok(LooseId::Id { id: 1, whole: true })
        );
        assert_eq!(
            loose_id("4294967296", "id"),
            Ok(LooseId::Id {
                id: 4_294_967_296,
                whole: true
            })
        );
        assert_eq!(
            loose_id("9007199254740991", "id"),
            Ok(LooseId::Id {
                id: 9_007_199_254_740_991,
                whole: true
            })
        );
        assert_eq!(
            loose_id("9007199254740992", "id"),
            Ok(LooseId::PrismaRejects)
        );
        assert_eq!(loose_id("1e16", "id"), Ok(LooseId::PrismaRejects));
        let received = |raw| match loose_id(raw, "id").unwrap_err() {
            ZodIssue::NotANumber { received, .. } => received,
            other => panic!("{other:?}"),
        };
        assert_eq!(received("abc"), "NaN");
        assert_eq!(received("1e400"), "Infinity");
        assert_eq!(received("-Infinity"), "-Infinity");
    }
}
