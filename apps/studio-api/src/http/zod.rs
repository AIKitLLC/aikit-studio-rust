//! The 400 the old routes send when zod v4 refuses a path or query value, and the
//! `z.coerce.number()` checks that raise it.
//!
//! WHY a copy of zod's wording: the old Worker (lumilink-be 7732475, measured 2026-12-22)
//! answers `{success:false, error:{name:"ZodError", message: JSON.stringify(issues, null, 2)}}`.
//! A client that shows or parses that text would see any change, so each issue keeps zod's own
//! keys, key order and message. The checks below follow what the Worker answered, case by case.

use laravel::prelude::*;
use serde_json::{Value, json};

use super::js_number::js_number;

const MAX_SAFE: f64 = 9_007_199_254_740_991.0;
const ROLES: [&str; 4] = ["OWNER", "ADMIN", "MEMBER", "VIEWER"];

/// One zod issue. `path` is the field name (zod's path has one segment on these routes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ZodIssue {
    /// NaN or an infinity: zod v4 numbers are finite. `received` is "NaN", "Infinity" or
    /// "-Infinity".
    NotANumber {
        path: &'static str,
        received: &'static str,
    },
    /// `.int()` on a number with a fraction.
    NotAnInt { path: &'static str },
    /// `.int()` past Number.MAX_SAFE_INTEGER either way; zod keeps checking after this one.
    OutsideSafeInt { path: &'static str, above: bool },
    /// `.positive()`.
    NotPositive { path: &'static str },
    /// `.max(n)`.
    AboveMax { path: &'static str, max: u32 },
    /// The member role enum.
    NotARole { path: &'static str },
    /// `z.string()` given nothing ("undefined") or a repeated query key ("array").
    NotAString {
        path: &'static str,
        received: &'static str,
    },
    /// `z.string().min(n)`.
    StringTooShort { path: &'static str, min: u32 },
    /// `z.enum(values)` on a value outside it, or on a repeated key.
    NotAnOption {
        path: &'static str,
        values: &'static [&'static str],
    },
}

impl ZodIssue {
    fn json(&self) -> Value {
        match *self {
            Self::NotANumber { path, received } => json!({
                "expected": "number",
                "code": "invalid_type",
                "received": received,
                "path": [path],
                "message": format!("Invalid input: expected number, received {received}"),
            }),
            Self::NotAnInt { path } => json!({
                "expected": "int",
                "format": "safeint",
                "code": "invalid_type",
                "path": [path],
                "message": "Invalid input: expected int, received number",
            }),
            Self::OutsideSafeInt { path, above: true } => json!({
                "code": "too_big",
                "maximum": 9_007_199_254_740_991_i64,
                "note": "Integers must be within the safe integer range.",
                "origin": "int",
                "inclusive": true,
                "path": [path],
                "message": "Too big: expected int to be <=9007199254740991",
            }),
            Self::OutsideSafeInt { path, above: false } => json!({
                "code": "too_small",
                "minimum": -9_007_199_254_740_991_i64,
                "note": "Integers must be within the safe integer range.",
                "origin": "int",
                "inclusive": true,
                "path": [path],
                "message": "Too small: expected int to be >=-9007199254740991",
            }),
            Self::NotPositive { path } => json!({
                "origin": "number",
                "code": "too_small",
                "minimum": 0,
                "inclusive": false,
                "path": [path],
                "message": "Too small: expected number to be >0",
            }),
            Self::AboveMax { path, max } => json!({
                "origin": "number",
                "code": "too_big",
                "maximum": max,
                "inclusive": true,
                "path": [path],
                "message": format!("Too big: expected number to be <={max}"),
            }),
            Self::NotARole { path } => json!({
                "code": "invalid_value",
                "values": ROLES,
                "path": [path],
                "message": "Invalid option: expected one of \"OWNER\"|\"ADMIN\"|\"MEMBER\"|\"VIEWER\"",
            }),
            Self::NotAString { path, received } => json!({
                "expected": "string",
                "code": "invalid_type",
                "path": [path],
                "message": format!("Invalid input: expected string, received {received}"),
            }),
            Self::StringTooShort { path, min } => json!({
                "origin": "string",
                "code": "too_small",
                "minimum": min,
                "inclusive": true,
                "path": [path],
                "message": format!("Too small: expected string to have >={min} characters"),
            }),
            Self::NotAnOption { path, values } => json!({
                "code": "invalid_value",
                "values": values,
                "path": [path],
                "message": format!(
                    "Invalid option: expected one of {}",
                    values.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join("|")
                ),
            }),
        }
    }
}

/// The default hook's 400 body.
pub fn response(issues: &[ZodIssue]) -> Response {
    let list = Value::Array(issues.iter().map(ZodIssue::json).collect());
    let message = serde_json::to_string_pretty(&list).unwrap_or_default();
    let body = json!({ "success": false, "error": { "name": "ZodError", "message": message } });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// `z.coerce.number()`: `Number(raw)`, refusing NaN and both infinities. `None` stands for a
/// repeated query key: Hono hands zod an array, and `Number(["2","3"])` is NaN.
pub fn coerce_number(raw: Option<&str>, path: &'static str) -> Result<f64, ZodIssue> {
    let n = raw.and_then(js_number).unwrap_or(f64::NAN);
    let received = if n.is_nan() {
        "NaN"
    } else if n == f64::INFINITY {
        "Infinity"
    } else if n == f64::NEG_INFINITY {
        "-Infinity"
    } else {
        return Ok(n);
    };
    Err(ZodIssue::NotANumber { path, received })
}

/// `z.coerce.number().int().positive()`, plus `.max(max)` when given. A fraction stops the
/// checks; the safe range, positive and max checks all report.
pub fn coerce_positive_int(
    raw: Option<&str>,
    path: &'static str,
    max: Option<u32>,
) -> Result<i64, Vec<ZodIssue>> {
    let n = coerce_number(raw, path).map_err(|i| vec![i])?;
    if n.fract() != 0.0 {
        return Err(vec![ZodIssue::NotAnInt { path }]);
    }
    let mut issues = Vec::new();
    if n.abs() > MAX_SAFE {
        issues.push(ZodIssue::OutsideSafeInt {
            path,
            above: n > 0.0,
        });
    }
    if n <= 0.0 {
        issues.push(ZodIssue::NotPositive { path });
    }
    if let Some(max) = max.filter(|m| n > f64::from(*m)) {
        issues.push(ZodIssue::AboveMax { path, max });
    }
    if issues.is_empty() {
        Ok(n as i64)
    } else {
        Err(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(raw: &str, max: Option<u32>) -> Result<i64, Vec<ZodIssue>> {
        coerce_positive_int(Some(raw), "page", max)
    }

    #[test]
    fn checks_report_like_the_old_worker() {
        assert_eq!(int(" 7 ", None), Ok(7));
        assert_eq!(int("0x10", None), Ok(16));
        assert_eq!(
            int("1.5", Some(100)),
            Err(vec![ZodIssue::NotAnInt { path: "page" }])
        );
        assert_eq!(
            int("100.5", Some(100)),
            Err(vec![ZodIssue::NotAnInt { path: "page" }])
        );
        assert_eq!(
            int("", None),
            Err(vec![ZodIssue::NotPositive { path: "page" }])
        );
        assert_eq!(
            int("1e20", Some(100)),
            Err(vec![
                ZodIssue::OutsideSafeInt {
                    path: "page",
                    above: true
                },
                ZodIssue::AboveMax {
                    path: "page",
                    max: 100
                },
            ])
        );
        assert_eq!(
            int("-1e20", None),
            Err(vec![
                ZodIssue::OutsideSafeInt {
                    path: "page",
                    above: false
                },
                ZodIssue::NotPositive { path: "page" },
            ])
        );
        let nan = ZodIssue::NotANumber {
            path: "page",
            received: "NaN",
        };
        assert_eq!(coerce_positive_int(None, "page", None), Err(vec![nan]));
        assert_eq!(int("abc", None), Err(vec![nan]));
    }

    #[test]
    fn body_is_zods_pretty_json() {
        let issue = ZodIssue::NotANumber {
            path: "id",
            received: "NaN",
        };
        let want = "[\n  {\n    \"expected\": \"number\",\n    \"code\": \"invalid_type\",\n    \"received\": \"NaN\",\n    \"path\": [\n      \"id\"\n    ],\n    \"message\": \"Invalid input: expected number, received NaN\"\n  }\n]";
        let text = serde_json::to_string_pretty(&Value::Array(vec![issue.json()])).unwrap();
        assert_eq!(text, want);
    }
}
