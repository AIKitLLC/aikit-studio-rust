//! GET /api/v1/organizations/{id}/management-permissions.
//!
//! Expected values from lumilink-be 7732475: GetOrgManagementPermissionsUseCase,
//! OrgAuthorizationService and shared/org-permissions.ts, plus the id behavior measured on the
//! old Worker on 2026-12-22. Every case is `parity`: run with BACKEND=old and BACKEND=new.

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

fn url(org: impl std::fmt::Display) -> String {
    format!("/api/v1/organizations/{org}/management-permissions")
}

fn org_404() -> Value {
    json!({ "success": false, "message": "Organization not found", "code": "ORG_NOT_FOUND" })
}

fn denied(body: &Value) -> Vec<String> {
    body["data"]["permissions"]
        .as_array()
        .unwrap_or_else(|| panic!("no permissions: {body}"))
        .iter()
        .filter(|p| p["allowed"] == json!(false))
        .map(|p| p["action"].as_str().unwrap().to_owned())
        .collect()
}

/// root (owner `boss`, ADMIN `admin`) > child (MEMBER `member`).
async fn two(x: &Ctx) -> (i64, i64, i64, i64, i64, i64) {
    let (boss, _) = x.f.user("PmBoss").await;
    let (admin, _) = x.f.user("PmAdmin").await;
    let (member, _) = x.f.user("PmMember").await;
    let (outsider, _) = x.f.user("PmOut").await;
    let root = x.f.org(None, boss).await;
    let child = x.f.org(Some(root), boss).await;
    x.f.member(root, boss, "OWNER").await;
    x.f.member(root, admin, "ADMIN").await;
    x.f.member(child, member, "MEMBER").await;
    (root, child, boss, admin, member, outsider)
}

// parity: the whole list, in OrgAction order, with labels; root-owner-only actions follow
// rootOwnerId, the rest follow the effective role (ADMIN inherited from the root).
#[tokio::test]
async fn ct_p01_lists_every_action_in_order() {
    let x = ctx().await;
    let (root, child, boss, admin, member, _) = two(&x).await;

    let (s, body) = x.get_as(boss, &url(root)).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(body["data"]["userRole"], json!("OWNER"));
    assert_eq!(body["data"]["isRootOwner"], json!(true));
    let list = body["data"]["permissions"].as_array().unwrap();
    assert_eq!(list.len(), 28);
    assert_eq!(
        list[0],
        json!({ "action": "org:create", "label": "Create Organization", "allowed": true, "requiresRootOwner": false })
    );
    assert_eq!(
        list[27],
        json!({ "action": "org:transfer_root_ownership", "label": "Transfer Root Ownership", "allowed": true, "requiresRootOwner": true })
    );
    assert!(denied(&body).is_empty());

    let (s, body) = x.get_as(admin, &url(child)).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(body["data"]["userRole"], json!("ADMIN"));
    assert_eq!(body["data"]["isRootOwner"], json!(false));
    assert_eq!(
        denied(&body),
        [
            "org:create_sub_org",
            "org:update",
            "org:delete",
            "org:restore",
            "org:toggle_status",
            "org:update_business_activities",
            "org:update_parent",
            "org:transfer_root_ownership"
        ]
    );

    let (s, body) = x.get_as(member, &url(child)).await;
    assert_eq!(
        (s, body["data"]["userRole"].clone()),
        (200, json!("MEMBER"))
    );
    // 10 OWNER-or-ADMIN actions, 6 OWNER-only, 2 root-owner-only.
    assert_eq!(denied(&body).len(), 18);
}

// parity: no role is not found; a fraction finds the org but no role; a whole number written
// with ".0" answers; past 2^53 - 1 is a 500; NaN is a 400.
#[tokio::test]
async fn ct_p02_access_and_odd_ids() {
    let x = ctx().await;
    let (root, child, boss, _, member, outsider) = two(&x).await;
    assert_eq!(x.get_as(outsider, &url(child)).await, (404, org_404()));
    assert_eq!(x.get_as(member, &url(root)).await, (404, org_404()));
    assert_eq!(
        x.get_as(boss, &url(format!("{root}.9"))).await,
        (404, org_404())
    );
    let (s, body) = x.get_as(boss, &url(format!("{root}.0"))).await;
    assert_eq!((s, body["data"]["userRole"].clone()), (200, json!("OWNER")));
    let internal = json!({ "success": false, "message": "Internal server error" });
    assert_eq!(
        x.get_as(boss, &url("9007199254740992")).await,
        (500, internal)
    );
    let (s, body) = x.get_as(boss, &url("abc")).await;
    assert_eq!((s, body["error"]["name"].clone()), (400, json!("ZodError")));
    x.f.set_org_status(child, "Inactive").await;
    let (s, _) = x.get_as(member, &url(child)).await;
    assert_eq!(s, 200);
    x.f.delete_org(child).await;
    assert_eq!(x.get_as(member, &url(child)).await, (404, org_404()));
}
