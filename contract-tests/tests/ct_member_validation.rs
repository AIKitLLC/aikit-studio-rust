//! The 400 bodies of the member routes, word for word.
//!
//! WHY a file of its own: ct_members checks status and `success:false` only. On 2026-12-22
//! the old Worker (lumilink-be 7732475) answered every refused value with zod v4's body, the
//! issues as pretty JSON text in `error.message`, while the new side still sent zod's older
//! `{issues}` shape. These cases pin the text, the issue order and the check order (query
//! before path). Every case is `parity`: run it with BACKEND=old and BACKEND=new.

use contract_tests::client::{Auth, Client};
use contract_tests::env::var;
use contract_tests::token;
use serde_json::{Value, json};

async fn get(path: &str) -> (u16, Value) {
    let t = token::session(&var("JWT_SECRET"), 1);
    Client::from_env().get(path, Auth::Bearer(&t)).await
}

fn nan(path: &str) -> Value {
    json!({ "expected": "number", "code": "invalid_type", "received": "NaN", "path": [path],
            "message": "Invalid input: expected number, received NaN" })
}
fn not_int(path: &str) -> Value {
    json!({ "expected": "int", "format": "safeint", "code": "invalid_type", "path": [path],
            "message": "Invalid input: expected int, received number" })
}
fn not_positive(path: &str) -> Value {
    json!({ "origin": "number", "code": "too_small", "minimum": 0, "inclusive": false,
            "path": [path], "message": "Too small: expected number to be >0" })
}
fn above(path: &str, max: u64) -> Value {
    json!({ "origin": "number", "code": "too_big", "maximum": max, "inclusive": true,
            "path": [path], "message": format!("Too big: expected number to be <={max}") })
}
fn unsafe_int(path: &str, big: bool) -> Value {
    if big {
        json!({ "code": "too_big", "maximum": 9007199254740991_i64,
                "note": "Integers must be within the safe integer range.", "origin": "int",
                "inclusive": true, "path": [path],
                "message": "Too big: expected int to be <=9007199254740991" })
    } else {
        json!({ "code": "too_small", "minimum": -9007199254740991_i64,
                "note": "Integers must be within the safe integer range.", "origin": "int",
                "inclusive": true, "path": [path],
                "message": "Too small: expected int to be >=-9007199254740991" })
    }
}
fn not_role() -> Value {
    json!({ "code": "invalid_value", "values": ["OWNER", "ADMIN", "MEMBER", "VIEWER"],
            "path": ["role"],
            "message": "Invalid option: expected one of \"OWNER\"|\"ADMIN\"|\"MEMBER\"|\"VIEWER\"" })
}

/// The body zod-openapi's default hook sends; key order inside the text is compared too.
fn zod_400(issues: Vec<Value>) -> Value {
    let text = serde_json::to_string_pretty(&Value::Array(issues)).unwrap();
    json!({ "success": false, "error": { "name": "ZodError", "message": text } })
}

const M: &str = "/api/v1/organizations";

// parity: each refused value gives zod v4's issue, in zod's key order.
#[tokio::test]
async fn ct_mv01_single_issues() {
    let cases = [
        (format!("{M}/abc/members"), vec![nan("orgId")]),
        (format!("{M}/0/members"), vec![not_positive("orgId")]),
        (format!("{M}/1.5/members"), vec![not_int("orgId")]),
        (
            format!("{M}/1/members?limit=101"),
            vec![above("limit", 100)],
        ),
        (format!("{M}/1/members?page="), vec![not_positive("page")]),
        (format!("{M}/1/members?role=owner"), vec![not_role()]),
        (
            format!("{M}/1/members?page=9007199254740992"),
            vec![unsafe_int("page", true)],
        ),
    ];
    for (path, issues) in cases {
        assert_eq!(get(&path).await, (400, zod_400(issues)), "{path}");
    }
}

// parity: zod reports every failing check of a field and every field, in schema order
// (role, search, page, limit), but a fraction stops that field's checks.
#[tokio::test]
async fn ct_mv02_many_issues_in_schema_order() {
    let cases = [
        (
            format!("{M}/1/members?limit=101&page=0&role=x"),
            vec![not_role(), not_positive("page"), above("limit", 100)],
        ),
        (
            format!("{M}/1/members?limit=1e20"),
            vec![unsafe_int("limit", true), above("limit", 100)],
        ),
        (
            format!("{M}/-1e20/members"),
            vec![unsafe_int("orgId", false), not_positive("orgId")],
        ),
        (format!("{M}/1/members?limit=100.5"), vec![not_int("limit")]),
        (
            format!("{M}/abc/members/xyz"),
            vec![nan("orgId"), nan("memberId")],
        ),
        (
            format!("{M}/0/members/1.5"),
            vec![not_positive("orgId"), not_int("memberId")],
        ),
    ];
    for (path, issues) in cases {
        assert_eq!(get(&path).await, (400, zod_400(issues)), "{path}");
    }
}

// parity: a repeated query key reaches zod as an array: NaN for a number, not an option for
// the role, not a string for search.
#[tokio::test]
async fn ct_mv03_repeated_keys_are_arrays() {
    let string_array = json!({ "expected": "string", "code": "invalid_type", "path": ["search"],
                               "message": "Invalid input: expected string, received array" });
    let cases = [
        (format!("{M}/1/members?page=2&page=3"), vec![nan("page")]),
        (
            format!("{M}/1/members?role=ADMIN&role=ADMIN"),
            vec![not_role()],
        ),
        (
            format!("{M}/1/members?search=a&search=b"),
            vec![string_array],
        ),
    ];
    for (path, issues) in cases {
        assert_eq!(get(&path).await, (400, zod_400(issues)), "{path}");
    }
}

// parity: the query is checked before the path, so a bad query hides a bad org id.
#[tokio::test]
async fn ct_mv04_query_before_path() {
    let path = format!("{M}/abc/members?limit=0");
    assert_eq!(
        get(&path).await,
        (400, zod_400(vec![not_positive("limit")]))
    );
}
