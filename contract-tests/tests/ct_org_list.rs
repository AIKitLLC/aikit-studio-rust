//! GET /api/v1/organizations: the caller's orgs, newest first, filtered and paged.
//!
//! Expected values from lumilink-be 7732475 (ListOrganizationsQuerySchema, getOrganizations'
//! scoped branch, findAccessibleUserOrgRoles) and from the old Worker, measured 2026-12-22.
//! The answer is not wrapped twice: `{data:[Organization], total, page, limit, totalPages}`.
//! Every case is `parity`: run with BACKEND=old and BACKEND=new.

use contract_tests::client::{Auth, Client};
use contract_tests::env::var;
use contract_tests::fixture::Fixture;
use contract_tests::token;
use serde_json::{Value, json};

struct Ctx {
    f: Fixture,
    c: Client,
    secret: String,
}

async fn ctx() -> Ctx {
    Ctx {
        f: Fixture::from_env().await,
        c: Client::from_env(),
        secret: var("JWT_SECRET"),
    }
}

impl Ctx {
    async fn list(&self, user: i64, query: &str) -> (u16, Value) {
        let t = token::session(&self.secret, user);
        let path = format!("/api/v1/organizations{query}");
        self.c.get(&path, Auth::Bearer(&t)).await
    }

    /// Ids in answer order, then total, page, limit, totalPages.
    async fn page(&self, user: i64, query: &str) -> (Vec<i64>, Value) {
        let (status, body) = self.list(user, query).await;
        assert_eq!(status, 200, "{query}: {body}");
        let ids = body["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["id"].as_i64().unwrap())
            .collect();
        let tail = json!([
            body["total"],
            body["page"],
            body["limit"],
            body["totalPages"]
        ]);
        (ids, tail)
    }
}

/// root R (ADMIN a) > c1 (MEMBER m) and c2 (Inactive) > g2; R > agent (AGENT kind);
/// x: an Inactive root where `a` is MEMBER. createdAt: c1 holds the T form, R and x the
/// space form of the same day, so text order puts c1 first; R and x tie (id order).
struct World {
    a: i64,
    m: i64,
    outsider: i64,
    r: i64,
    c1: i64,
    c2: i64,
    x: i64,
}

async fn world(x: &Ctx) -> World {
    let (a, _) = x.f.user("OlAdmin").await;
    let (m, _) = x.f.user("OlMember").await;
    let (outsider, _) = x.f.user("OlOut").await;
    let r = x.f.org(None, a).await;
    let c1 = x.f.org(Some(r), a).await;
    let c2 = x.f.org(Some(r), a).await;
    let g2 = x.f.org(Some(c2), a).await;
    let agent = x.f.org(Some(r), a).await;
    let xo = x.f.org(None, a).await;
    x.f.member(r, a, "ADMIN").await;
    x.f.member(c1, m, "MEMBER").await;
    x.f.member(xo, a, "MEMBER").await;
    x.f.set_org_status(c2, "Inactive").await;
    x.f.set_org_status(xo, "Inactive").await;
    x.f.set_org_kind(agent, "AGENT").await;
    for (org, raw) in [
        (r, "2026-11-07 16:49:23"),
        (c1, "2026-11-07T01:00:00.000+00:00"),
        (c2, "2026-11-06 10:00:00"),
        (g2, "2026-11-06 11:00:00"),
        (agent, "2026-11-08 00:00:00"),
        (xo, "2026-11-07 16:49:23"),
    ] {
        x.f.set_org_created(org, raw).await;
    }
    World {
        a,
        m,
        outsider,
        r,
        c1,
        c2,
        x: xo,
    }
}

fn tail(total: u64, page: Value, limit: Value, pages: Value) -> Value {
    json!([total, page, limit, pages])
}

// parity: who sees what, in D1's text order; inactive chains, AGENT orgs and strangers stay out.
#[tokio::test]
async fn ct_ol01_scope_and_order() {
    let x = ctx().await;
    let w = world(&x).await;
    assert_eq!(
        x.page(w.a, "").await,
        (vec![w.c1, w.r, w.x], tail(3, json!(1), json!(10), json!(1)))
    );
    assert_eq!(
        x.page(w.m, "").await,
        (vec![w.c1], tail(1, json!(1), json!(10), json!(1)))
    );
    assert_eq!(
        x.page(w.outsider, "").await,
        (vec![], tail(0, json!(1), json!(10), json!(0)))
    );
    let (s, body) = x.c.get("/api/v1/organizations", Auth::None).await;
    assert_eq!((s, body), (401, json!({ "error": "Unauthorized" })));
}

// parity: z.coerce.boolean and z.coerce.number as JS reads them.
#[tokio::test]
async fn ct_ol02_filters() {
    let x = ctx().await;
    let w = world(&x).await;
    let ids = |v: (Vec<i64>, Value)| v.0;
    assert_eq!(ids(x.page(w.a, "?status=Inactive").await), vec![w.x]);
    assert_eq!(ids(x.page(w.a, "?rootOnly=false").await), vec![w.r, w.x]);
    assert_eq!(ids(x.page(w.a, "?rootOnly=").await), vec![w.c1, w.r, w.x]);
    let under = format!("?parentId={}", w.r);
    assert_eq!(ids(x.page(w.a, &under).await), vec![w.c1]);
    let under_dot = format!("?parentId={}.0", w.r);
    assert_eq!(ids(x.page(w.a, &under_dot).await), vec![w.c1]);
    let half = format!("?parentId={}.5", w.r);
    assert!(ids(x.page(w.a, &half).await).is_empty());
    assert!(ids(x.page(w.a, "?parentId=").await).is_empty());
    // A deleted org shows only through a direct membership: x, not c1 (reached through R).
    x.f.delete_org(w.x).await;
    x.f.delete_org(w.c1).await;
    assert_eq!(ids(x.page(w.a, "").await), vec![w.r]);
    assert_eq!(ids(x.page(w.a, "?includeDeleted=0").await), vec![w.r, w.x]);
    let (_, body) = x.list(w.a, "?includeDeleted=true&status=Inactive").await;
    assert_eq!(body["data"][0]["isDeleted"], json!(true));
    assert!(ids(x.page(w.a, &format!("?parentId={}", w.c2)).await).is_empty());
}

// parity: LIKE on name or slug, A-Z folded only, `%` `_` `\` taken literally.
#[tokio::test]
async fn ct_ol03_search() {
    let x = ctx().await;
    let w = world(&x).await;
    x.f.set_org_name(w.r, "Alpha_Root").await;
    x.f.set_org_name(w.c1, "beta%One").await;
    x.f.set_org_name(w.x, "Éclair\\x").await;
    let ids = |v: (Vec<i64>, Value)| v.0;
    assert_eq!(ids(x.page(w.a, "?search=ALPHA").await), vec![w.r]);
    assert_eq!(ids(x.page(w.a, "?search=a_r").await), vec![w.r]);
    assert!(ids(x.page(w.a, "?search=aXr").await).is_empty());
    assert_eq!(ids(x.page(w.a, "?search=%25o").await), vec![w.c1]);
    assert_eq!(ids(x.page(w.a, "?search=%5Cx").await), vec![w.x]);
    assert_eq!(
        ids(x.page(w.a, "?search=%C3%A9clair").await),
        Vec::<i64>::new()
    );
    assert_eq!(ids(x.page(w.a, "?search=%C3%89CLAIR").await), vec![w.x]);
    assert_eq!(ids(x.page(w.a, "?search=").await), vec![w.c1, w.r, w.x]);
    // The slug matches too: every fixture slug starts with "contract-org".
    assert_eq!(
        ids(x.page(w.a, "?search=CONTRACT-ORG").await),
        vec![w.c1, w.r, w.x]
    );
}

// parity: page and limit are bound as JS computes them; SQLite decides the rest.
#[tokio::test]
async fn ct_ol04_paging() {
    let x = ctx().await;
    let w = world(&x).await;
    let (c1, r, xo) = (w.c1, w.r, w.x);
    let cases: Vec<(&str, Vec<i64>, Value)> = vec![
        (
            "?limit=2",
            vec![c1, r],
            tail(3, json!(1), json!(2), json!(2)),
        ),
        (
            "?page=2&limit=2",
            vec![xo],
            tail(3, json!(2), json!(2), json!(2)),
        ),
        (
            "?page=0&limit=-0",
            vec![c1, r, xo],
            tail(3, json!(1), json!(10), json!(1)),
        ),
        (
            "?limit=-1",
            vec![c1, r, xo],
            tail(3, json!(1), json!(-1), json!(-3)),
        ),
        (
            "?page=2&limit=-2",
            vec![c1, r, xo],
            tail(3, json!(2), json!(-2), json!(-1)),
        ),
        (
            "?page=-1&limit=2",
            vec![c1, r],
            tail(3, json!(-1), json!(2), json!(2)),
        ),
        (
            "?page=1.5&limit=2",
            vec![r, xo],
            tail(3, json!(1.5), json!(2), json!(2)),
        ),
        (
            "?page=1e1&limit=0x1",
            vec![],
            tail(3, json!(10), json!(1), json!(3)),
        ),
        (
            "?page=1e15&limit=1",
            vec![],
            tail(3, json!(1_000_000_000_000_000_u64), json!(1), json!(3)),
        ),
        (
            "?limit=%201%20",
            vec![c1],
            tail(3, json!(1), json!(1), json!(3)),
        ),
    ];
    for (q, want_ids, want_tail) in cases {
        assert_eq!(x.page(w.a, q).await, (want_ids, want_tail), "{q}");
    }
    let err_500 = json!({ "success": false, "message": "Internal server error" });
    for q in [
        "?limit=2.5",
        "?page=1.5&limit=3",
        "?limit=9.3e18",
        "?page=1e20&limit=1",
    ] {
        assert_eq!(x.list(w.a, q).await, (500, err_500.clone()), "{q}");
    }
}

fn nan(path: &str, received: &str) -> Value {
    json!({ "expected": "number", "code": "invalid_type", "received": received, "path": [path],
            "message": format!("Invalid input: expected number, received {received}") })
}

fn zod_400(issues: Vec<Value>) -> Value {
    let text = serde_json::to_string_pretty(&Value::Array(issues)).unwrap();
    json!({ "success": false, "error": { "name": "ZodError", "message": text } })
}

// parity: every refused key, in schema order; the session is checked first.
#[tokio::test]
async fn ct_ol05_validation() {
    let x = ctx().await;
    let (u, _) = x.f.user("OlZod").await;
    let q = "?limit=abc&page=1e400&parentId=x&search=a&search=b&status=Bad";
    let status_issue = json!({ "code": "invalid_value", "values": ["Active", "Inactive"],
        "path": ["status"], "message": "Invalid option: expected one of \"Active\"|\"Inactive\"" });
    let search_issue = json!({ "expected": "string", "code": "invalid_type", "path": ["search"],
        "message": "Invalid input: expected string, received array" });
    let want = zod_400(vec![
        status_issue.clone(),
        search_issue,
        nan("parentId", "NaN"),
        nan("page", "Infinity"),
        nan("limit", "NaN"),
    ]);
    assert_eq!(x.list(u, q).await, (400, want));
    let repeated = zod_400(vec![status_issue]);
    assert_eq!(
        x.list(u, "?status=Active&status=Active").await,
        (400, repeated)
    );
    // A repeated number key reaches zod as an array: Number([..]) is NaN.
    let twice = zod_400(vec![nan("parentId", "NaN"), nan("page", "NaN")]);
    assert_eq!(
        x.list(u, "?page=1&page=2&parentId=1&parentId=1").await,
        (400, twice)
    );
    let (s, body) =
        x.c.get(&format!("/api/v1/organizations{q}"), Auth::None)
            .await;
    assert_eq!((s, body), (401, json!({ "error": "Unauthorized" })));
}
