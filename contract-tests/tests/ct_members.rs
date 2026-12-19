//! Member reads: GET /api/v1/organizations/{orgId}/members and .../members/{memberId}.
//!
//! Label per case: `parity` = both backends must answer the same (run with BACKEND=old and
//! BACKEND=new). Expected values come from lumilink-be 7732475: use cases
//! ListOrganizationMembers / GetMemberById (ORG-HR-04), member-management.error-handler.ts,
//! verifyJWT, and the zod schemas of the member routes.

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

fn list(org: i64, query: &str) -> String {
    format!("/api/v1/organizations/{org}/members{query}")
}

fn one(org: i64, member: i64) -> String {
    format!("/api/v1/organizations/{org}/members/{member}")
}

fn ids(body: &Value) -> Vec<i64> {
    body["data"]["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_i64().unwrap())
        .collect()
}

const ORG_404: fn() -> Value =
    || json!({ "success": false, "message": "Organization not found", "code": "ORG_NOT_FOUND" });
const MEMBER_404: fn() -> Value = || json!({ "success": false, "message": "Member not found in this organization", "code": "MEMBER_NOT_FOUND" });

/// The keys the old route sends for a member (toMemberWithUserDto), in any order.
const MEMBER_KEYS: [&str; 11] = [
    "createdAt",
    "deletedAt",
    "id",
    "isActive",
    "isRootOwner",
    "joinedAt",
    "organizationId",
    "role",
    "updatedAt",
    "user",
    "userId",
];

fn keys(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    k.sort();
    k
}

// parity: a member lists their org; envelope is {data:{data,total,page,limit,totalPages}}.
#[tokio::test]
async fn ct_m01_member_lists_own_org_with_old_envelope() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let (viewer, viewer_name) = x.f.user("Viewer").await;
    let org = x.f.org(None, owner).await;
    let m_owner = x.f.member(org, owner, "OWNER").await;
    let m_viewer = x.f.member(org, viewer, "VIEWER").await;

    let (status, body) = x.get_as(viewer, &list(org, "")).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(keys(&body), ["data"]);
    assert_eq!(
        keys(&body["data"]),
        ["data", "limit", "page", "total", "totalPages"]
    );
    assert_eq!(ids(&body), vec![m_owner, m_viewer]);
    assert_eq!(
        (
            body["data"]["total"].as_i64(),
            body["data"]["page"].as_i64(),
            body["data"]["limit"].as_i64()
        ),
        (Some(2), Some(1), Some(20))
    );
    let second = &body["data"]["data"][1];
    assert_eq!(keys(second), MEMBER_KEYS);
    assert_eq!(second["role"], "VIEWER");
    assert_eq!(second["isActive"], true);
    assert_eq!(second["deletedAt"], Value::Null);
    assert_eq!(second["user"]["userName"], viewer_name.as_str());
    assert_eq!(
        second["user"]["email"],
        format!("{}@contract.test", viewer_name.to_lowercase())
    );
    let joined = second["joinedAt"].as_str().unwrap();
    assert!(
        joined.ends_with('Z') && joined.len() == 24,
        "toISOString format, got {joined}"
    );
}

// parity: limit/page slice the list; totalPages = ceil(total/limit).
#[tokio::test]
async fn ct_m02_pages() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let org = x.f.org(None, owner).await;
    let mut members = vec![x.f.member(org, owner, "OWNER").await];
    for _ in 0..2 {
        let (u, _) = x.f.user("Mem").await;
        members.push(x.f.member(org, u, "MEMBER").await);
    }
    let (status, body) = x.get_as(owner, &list(org, "?limit=2&page=2")).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(ids(&body), vec![members[2]]);
    assert_eq!(body["data"]["totalPages"], 2);
    let (_, beyond) = x.get_as(owner, &list(org, "?limit=2&page=9")).await;
    assert_eq!(ids(&beyond), Vec::<i64>::new());
    assert_eq!(beyond["data"]["total"], 3);
}

// parity: an OWNER or ADMIN of the parent reads the child; a parent MEMBER does not (ORG-HR-04).
#[tokio::test]
async fn ct_m03_parent_owner_inherits_parent_member_does_not() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let (pmember, _) = x.f.user("PMember").await;
    let (cmember, _) = x.f.user("CMember").await;
    let parent = x.f.org(None, owner).await;
    let child = x.f.org(Some(parent), owner).await;
    x.f.member(parent, owner, "OWNER").await;
    x.f.member(parent, pmember, "MEMBER").await;
    x.f.member(child, cmember, "MEMBER").await;

    assert_eq!(x.get_as(owner, &list(child, "")).await.0, 200);
    assert_eq!(x.get_as(pmember, &list(child, "")).await, (404, ORG_404()));
}

// parity: an outsider and an unknown org get the same 404 body (ORG-HR-04).
#[tokio::test]
async fn ct_m04_outsider_and_unknown_org_look_the_same() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let (outsider, _) = x.f.user("Out").await;
    let org = x.f.org(None, owner).await;
    x.f.member(org, owner, "OWNER").await;
    assert_eq!(x.get_as(outsider, &list(org, "")).await, (404, ORG_404()));
    assert_eq!(
        x.get_as(owner, &list(1_999_999_999, "")).await,
        (404, ORG_404())
    );
}

// parity: an org that is not Active is not found, even for its owner.
#[tokio::test]
async fn ct_m05_inactive_org_is_not_found() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let org = x.f.org(None, owner).await;
    x.f.member(org, owner, "OWNER").await;
    x.f.set_org_status(org, "Inactive").await;
    assert_eq!(x.get_as(owner, &list(org, "")).await, (404, ORG_404()));
}

// parity: a removed member is not listed and loses access.
#[tokio::test]
async fn ct_m06_removed_member_is_gone() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let (gone, _) = x.f.user("Gone").await;
    let org = x.f.org(None, owner).await;
    let m_owner = x.f.member(org, owner, "OWNER").await;
    let m_gone = x.f.member(org, gone, "MEMBER").await;
    x.f.remove_member(m_gone).await;
    let (_, body) = x.get_as(owner, &list(org, "")).await;
    assert_eq!(ids(&body), vec![m_owner]);
    assert_eq!(x.get_as(gone, &list(org, "")).await, (404, ORG_404()));
    assert_eq!(
        x.get_as(owner, &one(org, m_gone)).await,
        (404, MEMBER_404())
    );
}

// parity: role filter.
#[tokio::test]
async fn ct_m07_role_filter() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let (v, _) = x.f.user("Viewer").await;
    let org = x.f.org(None, owner).await;
    x.f.member(org, owner, "OWNER").await;
    let m_v = x.f.member(org, v, "VIEWER").await;
    let (_, body) = x.get_as(owner, &list(org, "?role=VIEWER")).await;
    assert_eq!(ids(&body), vec![m_v]);
}

// parity: get one member; a member of another org reads as not found.
#[tokio::test]
async fn ct_m08_get_member() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let (other, _) = x.f.user("Other").await;
    let org = x.f.org(None, owner).await;
    let org_b = x.f.org(None, other).await;
    let m_owner = x.f.member(org, owner, "OWNER").await;
    let m_other = x.f.member(org_b, other, "OWNER").await;

    let (status, body) = x.get_as(owner, &one(org, m_owner)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(keys(&body), MEMBER_KEYS);
    assert_eq!(body["id"], m_owner);
    assert_eq!(
        x.get_as(owner, &one(org, m_other)).await,
        (404, MEMBER_404())
    );
    assert_eq!(
        x.get_as(owner, &one(org, 1_999_999_999)).await,
        (404, MEMBER_404())
    );
    assert_eq!(
        x.get_as(owner, &one(org_b, m_other)).await,
        (404, ORG_404())
    );
}

// parity: 401 bodies of verifyJWT and getUserIdOrFail.
#[tokio::test]
async fn ct_m09_auth_failures() {
    let x = ctx().await;
    let path = list(1, "");
    assert_eq!(
        x.c.get(&path, Auth::None).await,
        (401, json!({ "error": "Unauthorized" }))
    );
    assert_eq!(
        x.c.get(&path, Auth::Bearer("not-a-jwt")).await,
        (401, json!({ "error": "Invalid token" }))
    );
    let aud = token::with_audience(&x.secret, 1);
    assert_eq!(
        x.c.get(&path, Auth::Bearer(&aud)).await,
        (401, json!({ "error": "Invalid token" }))
    );
    let exp = token::expired(&x.secret, 1);
    assert_eq!(
        x.c.get(&path, Auth::Bearer(&exp)).await,
        (401, json!({ "error": "Invalid token" }))
    );
    let other_key = token::session("another-secret", 1);
    assert_eq!(
        x.c.get(&path, Auth::Bearer(&other_key)).await,
        (401, json!({ "error": "Invalid token" }))
    );
    let bad = token::bad_user_id(&x.secret);
    let (status, body) = x.c.get(&path, Auth::Bearer(&bad)).await;
    assert_eq!(
        (status, &body["code"], &body["success"]),
        (401, &json!("AUTHENTICATION_ERROR"), &json!(false))
    );
}

// parity: zod rejects bad path and query values with 400 and success:false.
#[tokio::test]
async fn ct_m10_validation_400() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let org = x.f.org(None, owner).await;
    x.f.member(org, owner, "OWNER").await;
    for q in [
        "?limit=0",
        "?limit=101",
        "?page=0",
        "?page=1.5",
        "?role=owner",
        "?limit=abc",
    ] {
        let (status, body) = x.get_as(owner, &list(org, q)).await;
        assert_eq!(
            (status, &body["success"]),
            (400, &json!(false)),
            "{q}: {body}"
        );
    }
    let (status, _) = x.get_as(owner, "/api/v1/organizations/abc/members").await;
    assert_eq!(status, 400);
    // Coercion like Number(): " 2 " style values are fine.
    assert_eq!(
        x.get_as(owner, &list(org, "?limit=2.0&page=1")).await.0,
        200
    );
}

// parity: a GET signed only by the session cookie passes without an Origin header.
#[tokio::test]
async fn ct_m11_cookie_session_on_get() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let org = x.f.org(None, owner).await;
    x.f.member(org, owner, "OWNER").await;
    let t = token::session(&x.secret, owner);
    assert_eq!(x.c.get(&list(org, ""), Auth::Cookie(&t)).await.0, 200);
}

// parity: a row with an unknown role is listed but grants no access.
#[tokio::test]
async fn ct_m12_legacy_role_listed_not_granted() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let (legacy, _) = x.f.user("Legacy").await;
    let org = x.f.org(None, owner).await;
    x.f.member(org, owner, "OWNER").await;
    let m_legacy = x.f.member(org, legacy, "LEGACY").await;
    let (_, body) = x.get_as(owner, &list(org, "")).await;
    assert!(ids(&body).contains(&m_legacy));
    assert_eq!(x.get_as(legacy, &list(org, "")).await, (404, ORG_404()));
}

// UNVERIFIED on the old backend: how Prisma `contains` matches on D1 (case, `%`/`_`).
// The new module matches case-insensitively. Run with BACKEND=old to settle it; if the old
// backend differs, change the store, not this test's intent (same answer on both).
#[tokio::test]
async fn ct_m13_search_matches_like_the_old_backend() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let (anna, anna_name) = x.f.user("AnnaZ").await;
    let org = x.f.org(None, owner).await;
    x.f.member(org, owner, "OWNER").await;
    let m_anna = x.f.member(org, anna, "MEMBER").await;
    // Mixed case in the query; the old route lower-cases it before matching.
    let q = format!("?search={}", &anna_name[..6]);
    let (status, body) = x.get_as(owner, &list(org, &q)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(ids(&body), vec![m_anna]);
}

// parity, found by running on the old backend 2026-12-19: Prisma `contains` on D1 does not
// escape `%` and `_`, so they act as wildcards. Not a leak (the caller may list every member
// anyway), but the new module must match it, so it leaves them unescaped too.
#[tokio::test]
async fn ct_m14_search_wildcards_like_the_old_backend() {
    let x = ctx().await;
    let (owner, _) = x.f.user("Owner").await;
    let org = x.f.org(None, owner).await;
    let m_owner = x.f.member(org, owner, "OWNER").await;
    let (_, pct) = x.get_as(owner, &list(org, "?search=%25")).await;
    let (_, under) = x.get_as(owner, &list(org, "?search=_")).await;
    assert_eq!(
        ids(&pct),
        vec![m_owner],
        "% acts as a wildcard on the old backend"
    );
    assert_eq!(
        ids(&under),
        vec![m_owner],
        "_ acts as a wildcard on the old backend"
    );
}
