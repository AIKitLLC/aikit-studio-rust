//! `ListOrganizationsQuerySchema` (lumilink-be 7732475), checked the way zod v4 does:
//! status enum, search string, parentId/page/limit `z.coerce.number()`, rootOnly and
//! includeDeleted `z.coerce.boolean()`. Issues come in the schema's key order.
//!
//! WHY no int or range checks: the old schema has none. Whatever number zod lets through
//! goes on to the query (domain/org_list.rs decides what D1 then does with it).

use organization::domain::org_list::OrgListQuery;

use super::zod::{ZodIssue, coerce_number};

const STATUSES: &[&str] = &["Active", "Inactive"];

/// One query key as Hono hands it to zod: absent, one value, or an array when repeated.
enum Raw<'a> {
    Absent,
    One(&'a str),
    Many,
}

pub fn org_list_query(raw_query: Option<&str>) -> Result<OrgListQuery, Vec<ZodIssue>> {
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

    let status = match get("status") {
        Raw::Absent => None,
        Raw::One(v) => match STATUSES.iter().find(|s| **s == v) {
            Some(s) => Some(*s),
            None => {
                issues.push(ZodIssue::NotAnOption {
                    path: "status",
                    values: STATUSES,
                });
                None
            }
        },
        Raw::Many => {
            issues.push(ZodIssue::NotAnOption {
                path: "status",
                values: STATUSES,
            });
            None
        }
    };
    let search = match get("search") {
        Raw::Absent => None,
        Raw::One(v) => Some(v.to_owned()),
        Raw::Many => {
            issues.push(ZodIssue::NotAString {
                path: "search",
                received: "array",
            });
            None
        }
    };
    let mut number = |key: &'static str| {
        let raw = match get(key) {
            Raw::Absent => return None,
            Raw::One(v) => Some(v),
            Raw::Many => None,
        };
        coerce_number(raw, key)
            .map_err(|issue| issues.push(issue))
            .ok()
    };
    // rootOnly and includeDeleted sit between parentId and page in the schema, but
    // z.coerce.boolean never fails, so they add no issue to the order.
    let (parent_id, page, limit) = (number("parentId"), number("page"), number("limit"));
    // `Boolean(value)`: "" is false, any other text ("false", "0") is true, an array is true.
    let boolean = |key: &str| match get(key) {
        Raw::Absent => false,
        Raw::One(v) => !v.is_empty(),
        Raw::Many => true,
    };
    let (root_only, include_deleted) = (boolean("rootOnly"), boolean("includeDeleted"));
    if !issues.is_empty() {
        return Err(issues);
    }
    Ok(OrgListQuery {
        status,
        // `if (filters.search)`: an empty search filters nothing.
        search: search.filter(|s| !s.is_empty()),
        parent_id,
        root_only,
        include_deleted,
        page,
        limit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(q: &str) -> OrgListQuery {
        org_list_query(Some(q)).unwrap()
    }

    fn issues(q: &str) -> Vec<String> {
        org_list_query(Some(q))
            .unwrap_err()
            .iter()
            .map(|i| format!("{i:?}"))
            .collect()
    }

    #[test]
    fn booleans_follow_js_boolean() {
        assert!(ok("rootOnly=false").root_only);
        assert!(!ok("rootOnly=").root_only);
        assert!(ok("includeDeleted=0").include_deleted);
        assert!(ok("rootOnly=a&rootOnly=b").root_only);
    }

    #[test]
    fn numbers_follow_js_number() {
        assert_eq!(ok("parentId=").parent_id, Some(0.0));
        assert_eq!(ok("limit=0x10&page=1e1").limit, Some(16.0));
        assert_eq!(ok("page=1e1").page, Some(10.0));
        assert_eq!(ok("search=").search, None);
    }

    #[test]
    fn issues_come_in_schema_order() {
        let got = issues("limit=x&page=1e400&parentId=a&search=1&search=2&status=Bad");
        assert_eq!(got.len(), 5);
        assert!(got[0].contains("status"));
        assert!(got[1].contains("search"));
        assert!(got[2].contains("parentId"));
        assert!(got[3].contains("\"page\"") && got[3].contains("Infinity"));
        assert!(got[4].contains("\"limit\"") && got[4].contains("NaN"));
    }

    #[test]
    fn a_repeated_status_is_not_an_option() {
        assert!(issues("status=Active&status=Active")[0].contains("NotAnOption"));
    }
}
