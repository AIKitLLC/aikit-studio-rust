//! Org hierarchy reads: GET /api/v1/organizations/{id}/ancestors, /children, /descendants
//! and /tree.
//!
//! WHY these four first (W1-a): they only read the org table and the role chain the member
//! slice already serves, so they add columns, not a new access model. Expected values come
//! from lumilink-be 7732475: OrgReadAccessService.loadReadable, PrismaOrganizationQueryService
//! (mapToDto, getAncestors/getChildren/getDescendants/getHierarchyTree), parseSettings and
//! handleOrganizationError. Every case is `parity`: run it with BACKEND=old and BACKEND=new.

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
    async fn get_as(&self, user: i64, path: &str) -> (u16, Value) {
        let t = token::session(&self.secret, user);
        self.c.get(path, Auth::Bearer(&t)).await
    }
}

const READS: [&str; 4] = ["ancestors", "children", "descendants", "tree"];

fn url(org: impl std::fmt::Display, read: &str) -> String {
    format!("/api/v1/organizations/{org}/{read}")
}

fn ids(body: &Value) -> Vec<i64> {
    body["data"]
        .as_array()
        .unwrap_or_else(|| panic!("no data list: {body}"))
        .iter()
        .map(|o| o["id"].as_i64().unwrap())
        .collect()
}

/// The tree as nested (id, children) pairs, children in wire order.
fn shape(node: &Value) -> Value {
    let kids: Vec<Value> = node["children"]
        .as_array()
        .unwrap_or_else(|| panic!("no children: {node}"))
        .iter()
        .map(shape)
        .collect();
    json!([node["id"], kids])
}

fn org_404() -> Value {
    json!({ "success": false, "message": "Organization not found", "code": "ORG_NOT_FOUND" })
}

/// mapToDto's keys, in the order it builds them.
const ORG_KEYS: [&str; 15] = [
    "id",
    "publicId",
    "name",
    "slug",
    "rootOwnerId",
    "parentId",
    "path",
    "depth",
    "status",
    "settings",
    "isDeleted",
    "deletedAt",
    "createdAt",
    "updatedAt",
    "businessActivities",
];

fn defaults() -> Value {
    json!({
        "general": {},
        "contact": { "socialLinks": {} },
        "accessControl": { "enableDomainSuggestion": false, "allowDomainJoinRequest": false }
    })
}

/// root > a > a1, root > b. `admin` is ADMIN of root, `member` MEMBER of a, `outsider` nothing.
struct Tree {
    root: i64,
    a: i64,
    a1: i64,
    b: i64,
    admin: i64,
    member: i64,
    outsider: i64,
}

async fn tree(x: &Ctx) -> Tree {
    let (admin, _) = x.f.user("HrAdmin").await;
    let (member, _) = x.f.user("HrMember").await;
    let (outsider, _) = x.f.user("HrOut").await;
    let root = x.f.org(None, admin).await;
    let a = x.f.org(Some(root), admin).await;
    let a1 = x.f.org(Some(a), admin).await;
    let b = x.f.org(Some(root), admin).await;
    x.f.member(root, admin, "ADMIN").await;
    x.f.member(a, member, "MEMBER").await;
    Tree {
        root,
        a,
        a1,
        b,
        admin,
        member,
        outsider,
    }
}

// parity: each read answers {data: ...} with the old order: ancestors and descendants by path,
// the tree nested by parent. A member of `a` reads `a`; the root's ADMIN reads everything
// below (only OWNER and ADMIN pass down, resolveEffectiveOrgRole).
#[tokio::test]
async fn ct_h01_reads_return_old_order() {
    let x = ctx().await;
    let t = tree(&x).await;

    let (s, body) = x.get_as(t.member, &url(t.a, "ancestors")).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(ids(&body), vec![t.root]);

    let (s, body) = x.get_as(t.admin, &url(t.a1, "ancestors")).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(ids(&body), vec![t.root, t.a]);

    let (s, body) = x.get_as(t.member, &url(t.a1, "ancestors")).await;
    assert_eq!((s, body), (404, org_404()), "MEMBER does not pass down");

    let (s, body) = x.get_as(t.admin, &url(t.root, "descendants")).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(ids(&body), vec![t.a, t.a1, t.b]);

    let (s, body) = x.get_as(t.admin, &url(t.root, "tree")).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(
        shape(&body["data"]),
        json!([t.root, [[t.a, [[t.a1, []]]], [t.b, []]]])
    );

    let (s, body) = x.get_as(t.admin, &url(t.root, "ancestors")).await;
    assert_eq!((s, body), (200, json!({ "data": [] })));
}

// parity: children sort by name in byte order (SQLite BINARY): uppercase before "_" before
// lowercase. A locale collation would put "_mid" first and mix the cases.
#[tokio::test]
async fn ct_h02_children_sort_by_name_bytes() {
    let x = ctx().await;
    let t = tree(&x).await;
    let c = x.f.org(Some(t.root), t.admin).await;
    let d = x.f.org(Some(t.root), t.admin).await;
    x.f.set_org_name(t.a, "beta").await;
    x.f.set_org_name(t.b, "Alpha").await;
    x.f.set_org_name(c, "_mid").await;
    x.f.set_org_name(d, "Zed").await;
    let (s, body) = x.get_as(t.admin, &url(t.root, "children")).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(ids(&body), vec![t.b, d, c, t.a]);
}

// parity: the DTO keys come in mapToDto's order, depth counts path segments, and a missing
// settings value reads as the defaults.
#[tokio::test]
async fn ct_h03_dto_keys_depth_and_default_settings() {
    let x = ctx().await;
    let t = tree(&x).await;
    let (s, body) = x.get_as(t.admin, &url(t.a, "children")).await;
    assert_eq!(s, 200, "{body}");
    let org = &body["data"][0];
    let keys: Vec<&str> = org
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ORG_KEYS);
    assert_eq!(org["id"], json!(t.a1));
    assert_eq!(org["depth"], json!(3));
    assert_eq!(org["parentId"], json!(t.a));
    assert_eq!(org["rootOwnerId"], json!(t.admin));
    assert_eq!(org["isDeleted"], json!(false));
    assert_eq!(org["deletedAt"], Value::Null);
    assert_eq!(org["businessActivities"], json!([]));
    assert_eq!(org["settings"], defaults());

    let (_, body) = x.get_as(t.admin, &url(t.root, "tree")).await;
    let keys: Vec<&str> = body["data"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut want = ORG_KEYS.to_vec();
    want.push("children");
    assert_eq!(keys, want);
}

// parity: no role on the org or any ancestor is ORG_NOT_FOUND on all four reads, and a member
// of a child cannot read the parent (roles inherit down, not up).
#[tokio::test]
async fn ct_h04_no_role_is_404() {
    let x = ctx().await;
    let t = tree(&x).await;
    for read in READS {
        let (s, body) = x.get_as(t.outsider, &url(t.a, read)).await;
        assert_eq!((s, body), (404, org_404()), "outsider {read}");
        let (s, body) = x.get_as(t.member, &url(t.root, read)).await;
        assert_eq!((s, body), (404, org_404()), "member of child {read}");
    }
}

// parity: verifyJWT runs first: no credential is 401 before the id is even parsed.
#[tokio::test]
async fn ct_h05_no_token_is_401() {
    let x = ctx().await;
    for read in READS {
        let (s, body) = x.c.get(&url("abc", read), Auth::None).await;
        assert_eq!(
            (s, body),
            (401, json!({ "error": "Unauthorized" })),
            "{read}"
        );
    }
}

/// The 400 the old Worker sends today (zod v4): issues as pretty JSON text in `message`.
fn zod_400(received: &str) -> Value {
    let issues = format!(
        "[\n  {{\n    \"expected\": \"number\",\n    \"code\": \"invalid_type\",\n    \"received\": \"{received}\",\n    \"path\": [\n      \"id\"\n    ],\n    \"message\": \"Invalid input: expected number, received {received}\"\n  }}\n]"
    );
    json!({ "success": false, "error": { "name": "ZodError", "message": issues } })
}

// parity: zod v4's `z.coerce.number()` refuses NaN and both infinities; zero and negatives
// pass validation and read as not found.
#[tokio::test]
async fn ct_h06_id_validation() {
    let x = ctx().await;
    let t = tree(&x).await;
    for read in READS {
        for (raw, received) in [
            ("abc", "NaN"),
            ("Infinity", "Infinity"),
            ("1e400", "Infinity"),
            ("-Infinity", "-Infinity"),
        ] {
            let (s, body) = x.get_as(t.admin, &url(raw, read)).await;
            assert_eq!((s, body), (400, zod_400(received)), "{read} {raw}");
        }
        for id in ["0", "-1", "0.5"] {
            let (s, body) = x.get_as(t.admin, &url(id, read)).await;
            assert_eq!((s, body), (404, org_404()), "{read} {id}");
        }
    }
}

// parity: Prisma cuts a fraction toward zero ("<a>.9" reads org a), and throws past
// Number.MAX_SAFE_INTEGER, which the old handler answers as a 500.
#[tokio::test]
async fn ct_h07_odd_numbers() {
    let x = ctx().await;
    let t = tree(&x).await;
    let (s, plain) = x.get_as(t.admin, &url(t.a, "children")).await;
    assert_eq!(s, 200, "{plain}");
    let (s, body) = x
        .get_as(t.admin, &url(format!("{}.9", t.a), "children"))
        .await;
    assert_eq!((s, body), (200, plain));
    let (s, body) = x
        .get_as(t.admin, &url("9007199254740991", "children"))
        .await;
    assert_eq!((s, body), (404, org_404()));
    let internal = json!({ "success": false, "message": "Internal server error" });
    for id in ["9007199254740992", "1e16"] {
        let (s, body) = x.get_as(t.admin, &url(id, "children")).await;
        assert_eq!((s, body), (500, internal.clone()), "{id}");
    }
}

// parity: an Inactive target is still readable (allowInactiveTarget), and Inactive children
// stay in the lists; deleted orgs are not found and drop out of every list.
#[tokio::test]
async fn ct_h08_inactive_and_deleted() {
    let x = ctx().await;
    let t = tree(&x).await;
    x.f.set_org_status(t.a, "Inactive").await;
    let (s, body) = x.get_as(t.member, &url(t.a, "children")).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(ids(&body), vec![t.a1]);
    let (s, body) = x.get_as(t.admin, &url(t.root, "descendants")).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(ids(&body), vec![t.a, t.a1, t.b]);

    x.f.delete_org(t.b).await;
    let (s, body) = x.get_as(t.admin, &url(t.b, "tree")).await;
    assert_eq!((s, body), (404, org_404()));
    let (s, body) = x.get_as(t.admin, &url(t.root, "children")).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(ids(&body), vec![t.a]);
}

// parity: settings are merged with the defaults on read: unknown keys drop, set keys keep
// their place, a non-object reads as the defaults.
#[tokio::test]
async fn ct_h09_settings_shapes() {
    let x = ctx().await;
    let t = tree(&x).await;
    let cases = [
        (
            r#"{"x":1,"general":{"description":"d","logo":null},"contact":{"socialLinks":{"x":"@a"}}}"#,
            json!({
                "general": { "description": "d" },
                "contact": { "socialLinks": { "x": "@a" } },
                "accessControl": { "enableDomainSuggestion": false, "allowDomainJoinRequest": false }
            }),
        ),
        (
            r#"{"accessControl":{"defaultJoinRole":"MEMBER","allowDomainJoinRequest":true}}"#,
            json!({
                "general": {},
                "contact": { "socialLinks": {} },
                "accessControl": {
                    "enableDomainSuggestion": false,
                    "allowDomainJoinRequest": true,
                    "defaultJoinRole": "MEMBER"
                }
            }),
        ),
        (r#""text""#, defaults()),
        ("", defaults()),
    ];
    for (raw, want) in cases {
        x.f.set_org_settings(t.a1, Some(raw)).await;
        let (s, body) = x.get_as(t.admin, &url(t.a, "children")).await;
        assert_eq!(s, 200, "{raw}: {body}");
        assert_eq!(body["data"][0]["settings"], want, "{raw}");
    }
}

// parity: settings that are not JSON throw inside the org lookup, before the role check, so
// even an outsider gets ORG_INVALID_SETTINGS; one bad row also fails a list. The message ends
// with the parser's own text, so only its start is compared.
#[tokio::test]
async fn ct_h10_invalid_settings() {
    let x = ctx().await;
    let t = tree(&x).await;
    x.f.set_org_settings(t.a1, Some("{not json")).await;
    let check = |s: u16, body: &Value| {
        assert_eq!(s, 400, "{body}");
        assert_eq!(body["success"], json!(false));
        assert_eq!(body["code"], json!("ORG_INVALID_SETTINGS"));
        let msg = body["message"].as_str().unwrap();
        assert!(
            msg.starts_with("Invalid organization settings: Failed to parse organization settings"),
            "{msg}"
        );
    };
    let (s, body) = x.get_as(t.outsider, &url(t.a1, "tree")).await;
    check(s, &body);
    let (s, body) = x.get_as(t.admin, &url(t.a, "children")).await;
    check(s, &body);
}
