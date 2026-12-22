//! GET /api/v1/organizations/check-slug and /api/v1/organizations/slug/{slug}.
//!
//! Expected values from lumilink-be 7732475: CheckSlugAvailabilityUseCase
//! (PrismaOrganizationRepository.existsBySlug), GetOrganizationBySlugUseCase
//! (getOrganizationBySlug + OrgReadAccessService.assertCanRead), and zod v4 bodies measured on
//! the old Worker on 2026-12-22. Every case is `parity`: run with BACKEND=old and BACKEND=new.

use contract_tests::client::{Auth, Client};
use contract_tests::env::var;
use contract_tests::fixture::{Fixture, unique};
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

const M: &str = "/api/v1/organizations";

fn org_404() -> Value {
    json!({ "success": false, "message": "Organization not found", "code": "ORG_NOT_FOUND" })
}

fn zod_400(issue: Value) -> Value {
    let text = serde_json::to_string_pretty(&json!([issue])).unwrap();
    json!({ "success": false, "error": { "name": "ZodError", "message": text } })
}

/// root (ADMIN `admin`) > child (MEMBER `member`); both get a known slug.
struct Two {
    child: i64,
    root_slug: String,
    child_slug: String,
    admin: i64,
    member: i64,
    outsider: i64,
}

async fn two(x: &Ctx) -> Two {
    let (admin, _) = x.f.user("SlAdmin").await;
    let (member, _) = x.f.user("SlMember").await;
    let (outsider, _) = x.f.user("SlOut").await;
    let root = x.f.org(None, admin).await;
    let child = x.f.org(Some(root), admin).await;
    x.f.member(root, admin, "ADMIN").await;
    x.f.member(child, member, "MEMBER").await;
    let root_slug = unique("ct-slug-root").to_lowercase();
    let child_slug = unique("ct-slug-child").to_lowercase();
    x.f.set_org_slug(root, &root_slug).await;
    x.f.set_org_slug(child, &child_slug).await;
    Two {
        child,
        root_slug,
        child_slug,
        admin,
        member,
        outsider,
    }
}

// parity: a slug held by a live org is taken, whoever asks; a deleted org frees it.
#[tokio::test]
async fn ct_s01_check_slug() {
    let x = ctx().await;
    let t = two(&x).await;
    let taken = json!({ "data": { "available": false, "reason": "Slug is already taken" } });
    let free = json!({ "data": { "available": true } });
    let check = |slug: &str| format!("{M}/check-slug?slug={slug}");
    assert_eq!(
        x.get_as(t.outsider, &check(&t.root_slug)).await,
        (200, taken)
    );
    let never = unique("ct-slug-never").to_lowercase();
    assert_eq!(
        x.get_as(t.outsider, &check(&never)).await,
        (200, free.clone())
    );
    x.f.delete_org(t.child).await;
    assert_eq!(x.get_as(t.admin, &check(&t.child_slug)).await, (200, free));
}

// parity: zod v4 on the required `slug: z.string().min(1)`.
#[tokio::test]
async fn ct_s02_check_slug_validation() {
    let x = ctx().await;
    let t = two(&x).await;
    let not_string = |received: &str| {
        json!({ "expected": "string", "code": "invalid_type", "path": ["slug"],
                "message": format!("Invalid input: expected string, received {received}") })
    };
    let short = json!({ "origin": "string", "code": "too_small", "minimum": 1, "inclusive": true,
                        "path": ["slug"], "message": "Too small: expected string to have >=1 characters" });
    let cases = [
        (format!("{M}/check-slug"), not_string("undefined")),
        (format!("{M}/check-slug?slug=a&slug=b"), not_string("array")),
        (format!("{M}/check-slug?slug="), short),
    ];
    for (path, issue) in cases {
        assert_eq!(
            x.get_as(t.admin, &path).await,
            (400, zod_400(issue)),
            "{path}"
        );
    }
    let (s, body) = x.c.get(&format!("{M}/check-slug?slug=x"), Auth::None).await;
    assert_eq!((s, body), (401, json!({ "error": "Unauthorized" })));
}

// parity: by slug reads like by id: own org, inherited ADMIN below, outsider and missing slug
// not found, inactive target readable, deleted not found.
#[tokio::test]
async fn ct_s03_org_by_slug_access() {
    let x = ctx().await;
    let t = two(&x).await;
    let by = |slug: &str| format!("{M}/slug/{slug}");

    let (s, body) = x.get_as(t.member, &by(&t.child_slug)).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(body["data"]["id"], json!(t.child));
    assert_eq!(body["data"]["slug"], json!(t.child_slug));
    assert_eq!(body["data"]["depth"], json!(2));

    let (s, body) = x.get_as(t.admin, &by(&t.child_slug)).await;
    assert_eq!((s, body["data"]["id"].clone()), (200, json!(t.child)));

    assert_eq!(
        x.get_as(t.member, &by(&t.root_slug)).await,
        (404, org_404())
    );
    assert_eq!(
        x.get_as(t.outsider, &by(&t.child_slug)).await,
        (404, org_404())
    );
    assert_eq!(
        x.get_as(t.admin, &by("ct-slug-missing-%20x")).await,
        (404, org_404())
    );

    x.f.set_org_status(t.child, "Inactive").await;
    let (s, body) = x.get_as(t.member, &by(&t.child_slug)).await;
    assert_eq!(
        (s, body["data"]["status"].clone()),
        (200, json!("Inactive"))
    );

    x.f.delete_org(t.child).await;
    assert_eq!(
        x.get_as(t.admin, &by(&t.child_slug)).await,
        (404, org_404())
    );
}

// parity: settings that are not JSON fail inside the lookup, before the role check.
#[tokio::test]
async fn ct_s04_org_by_slug_invalid_settings() {
    let x = ctx().await;
    let t = two(&x).await;
    x.f.set_org_settings(t.child, Some("{not json")).await;
    let (s, body) = x
        .get_as(t.outsider, &format!("{M}/slug/{}", t.child_slug))
        .await;
    assert_eq!(s, 400, "{body}");
    assert_eq!(body["code"], json!("ORG_INVALID_SETTINGS"));
}
