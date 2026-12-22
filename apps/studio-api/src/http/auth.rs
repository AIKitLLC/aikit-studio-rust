//! Session check, copied from lumilink-be `verifyJWT` + `getUserIdOrFail` (7732475).
//!
//! Order: `Authorization: Bearer` first, else the session cookie. A GET signed only by the
//! cookie needs no Origin check (old `cookieCredentialAllowed`: safe methods pass). HS256 key
//! JWT_SECRET; a session token has a `userId` (string or number) and no `aud`.

use axum::http::HeaderMap;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde_json::Value;

use super::js_number::js_number;

const SECURE_COOKIE: &str = "__Host-studio_session";
const LOCAL_COOKIE: &str = "studio_session";

/// A caller who passed the session check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionUser {
    /// `Number(userId)` when it is a whole number, else `None`: every org then reads as not
    /// found and the org list is empty.
    ///
    /// Known gap, measured on the old Worker 2026-12-22: it reads a fraction below 2^53 as
    /// its integer part ("1.5" acts as user 1), and answers 500 at its first lookup
    /// for an id of 2^53 or more. Left as is: only the old backend's own signer mints these
    /// tokens, and it writes integer ids (scored in docs/p1-measurements.md).
    pub user_id: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthFailure {
    /// No credential at all: 401 `{"error":"Unauthorized"}`.
    NoToken,
    /// Bad signature, expired, wrong shape, or not a session token: 401 `{"error":"Invalid token"}`.
    InvalidToken,
    /// Valid token whose userId is not a positive number: 401 AUTHENTICATION_ERROR envelope.
    BadUserId,
}

pub fn authenticate(headers: &HeaderMap, secret: &[u8]) -> Result<SessionUser, AuthFailure> {
    let token = session_token(headers).ok_or(AuthFailure::NoToken)?;
    let claims = verify(&token, secret).ok_or(AuthFailure::InvalidToken)?;
    let user_id = user_id_claim(&claims).ok_or(AuthFailure::InvalidToken)?;
    let n = js_number(&user_id)
        .filter(|n| *n > 0.0)
        .ok_or(AuthFailure::BadUserId)?;
    let user_id = (n.fract() == 0.0 && n <= i64::MAX as f64).then_some(n as i64);
    Ok(SessionUser { user_id })
}

fn session_token(headers: &HeaderMap) -> Option<String> {
    let bearer = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|auth| auth.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|t| !t.is_empty());
    if let Some(token) = bearer {
        return Some(token.to_owned());
    }
    // The old Worker picks the cookie by the request URL's scheme; behind the gateway the
    // scheme arrives as X-Forwarded-Proto.
    let https = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        == Some("https");
    let name = if https { SECURE_COOKIE } else { LOCAL_COOKIE };
    let cookie = headers.get("cookie").and_then(|v| v.to_str().ok())?;
    cookie.split(';').find_map(|part| {
        let (k, v) = part.split_once('=')?;
        (k.trim() == name)
            .then(|| v.to_owned())
            .filter(|v| !v.is_empty())
    })
}

/// jose `jwtVerify` with a shared secret: any HS algorithm, `exp`/`nbf` checked when present,
/// no clock leeway. Any `aud` is refused (jsonwebtoken refuses an aud nobody expects, and
/// `assertSessionClaims` refuses an aud anyway).
fn verify(token: &str, secret: &[u8]) -> Option<Value> {
    let mut v = Validation::new(Algorithm::HS256);
    v.algorithms = vec![Algorithm::HS256, Algorithm::HS384, Algorithm::HS512];
    v.required_spec_claims.clear();
    v.leeway = 0;
    v.validate_exp = true;
    v.validate_nbf = true;
    let key = DecodingKey::from_secret(secret).ok()?;
    let data = decode::<Value>(token, &key, &v).ok()?;
    let claims = data.claims;
    if claims.get("aud").is_some() {
        return None;
    }
    Some(claims)
}

/// `assertSessionClaims`: userId must be a non-empty string or a number.
fn user_id_claim(claims: &Value) -> Option<String> {
    match claims.get("userId")? {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}
