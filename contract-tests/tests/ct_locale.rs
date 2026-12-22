//! GET /api/v1/organizations/{id}/locale-defaults.
//!
//! Expected values from lumilink-be 7732475: GetOrgLocaleDefaultsUseCase (loadReadable, then
//! PrismaOrgLocaleDefaultsRepository.find read through OrgLocaleDefaults.fromStored), the
//! route's `id: z.coerce.number().int().positive()`, and zod v4 bodies measured on the old
//! Worker on 2026-12-22. Every case is `parity`: run with BACKEND=old and BACKEND=new.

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
    format!("/api/v1/organizations/{org}/locale-defaults")
}

fn data(locale: Option<&str>, tz: Option<&str>) -> Value {
    json!({ "data": { "locale": locale, "timeZone": tz } })
}

fn org_404() -> Value {
    json!({ "success": false, "message": "Organization not found", "code": "ORG_NOT_FOUND" })
}

/// root (ADMIN `admin`) > child (MEMBER `member`), and `outsider`.
async fn two(x: &Ctx) -> (i64, i64, i64, i64, i64) {
    let (admin, _) = x.f.user("LcAdmin").await;
    let (member, _) = x.f.user("LcMember").await;
    let (outsider, _) = x.f.user("LcOut").await;
    let root = x.f.org(None, admin).await;
    let child = x.f.org(Some(root), admin).await;
    x.f.member(root, admin, "ADMIN").await;
    x.f.member(child, member, "MEMBER").await;
    (root, child, admin, member, outsider)
}

// parity: nothing stored reads as two nulls; access follows loadReadable.
#[tokio::test]
async fn ct_l01_access_and_defaults() {
    let x = ctx().await;
    let (root, child, admin, member, outsider) = two(&x).await;
    assert_eq!(x.get_as(member, &url(child)).await, (200, data(None, None)));
    assert_eq!(x.get_as(admin, &url(child)).await, (200, data(None, None)));
    assert_eq!(x.get_as(member, &url(root)).await, (404, org_404()));
    assert_eq!(x.get_as(outsider, &url(child)).await, (404, org_404()));
    x.f.set_org_status(child, "Inactive").await;
    assert_eq!(x.get_as(member, &url(child)).await, (200, data(None, None)));
    x.f.delete_org(child).await;
    assert_eq!(x.get_as(admin, &url(child)).await, (404, org_404()));
    let (s, body) = x.c.get(&url(child), Auth::None).await;
    assert_eq!((s, body), (401, json!({ "error": "Unauthorized" })));
}

/// Stored locale, stored zone, then what the read should answer for each.
type Case = (
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
);

// parity: stored values pass through fromStored: a locale outside vi and en, a fixed offset,
// an unknown zone or a name without the IANA shape read as null; Intl matches case-blind.
#[tokio::test]
async fn ct_l02_stored_values_are_checked_on_read() {
    let x = ctx().await;
    let (_, child, _, member, _) = two(&x).await;
    let cases: [Case; 9] = [
        (
            Some("en"),
            Some("Asia/Ho_Chi_Minh"),
            Some("en"),
            Some("Asia/Ho_Chi_Minh"),
        ),
        (Some("vi"), Some("UTC"), Some("vi"), Some("UTC")),
        (Some("fr"), Some("asia/saigon"), None, Some("asia/saigon")),
        (Some("EN"), Some("Etc/GMT+7"), None, None),
        (None, Some("+07:00"), None, None),
        (None, Some("Mars/Base"), None, None),
        (None, Some("GMT"), None, None),
        (None, Some("US/Eastern"), None, Some("US/Eastern")),
        (None, Some(""), None, None),
    ];
    for (locale, tz, want_locale, want_tz) in cases {
        x.f.set_org_locale(child, locale, tz).await;
        let got = x.get_as(member, &url(child)).await;
        assert_eq!(got, (200, data(want_locale, want_tz)), "{locale:?} {tz:?}");
    }
}

// parity: the id is `z.coerce.number().int().positive()`, zod v4's wording.
#[tokio::test]
async fn ct_l03_id_validation() {
    let x = ctx().await;
    let (_, _, admin, _, _) = two(&x).await;
    let zod = |issue: Value| {
        let text = serde_json::to_string_pretty(&json!([issue])).unwrap();
        json!({ "success": false, "error": { "name": "ZodError", "message": text } })
    };
    let nan = json!({ "expected": "number", "code": "invalid_type", "received": "NaN", "path": ["id"],
                      "message": "Invalid input: expected number, received NaN" });
    let small = json!({ "origin": "number", "code": "too_small", "minimum": 0, "inclusive": false,
                        "path": ["id"], "message": "Too small: expected number to be >0" });
    let not_int = json!({ "expected": "int", "format": "safeint", "code": "invalid_type",
                          "path": ["id"], "message": "Invalid input: expected int, received number" });
    assert_eq!(x.get_as(admin, &url("abc")).await, (400, zod(nan)));
    assert_eq!(x.get_as(admin, &url("0")).await, (400, zod(small)));
    assert_eq!(x.get_as(admin, &url("1.5")).await, (400, zod(not_int)));
}
