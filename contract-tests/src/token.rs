//! Session tokens shaped like the old `generateJWT`: HS256, `userId` claim, no `aud`.

use jsonwebtoken::{EncodingKey, Header, encode};
use serde_json::{Value, json};

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

pub fn sign(secret: &str, claims: &Value) -> String {
    let key = EncodingKey::from_secret(secret.as_bytes()).expect("non-empty test secret");
    encode(&Header::default(), claims, &key).expect("sign test token")
}

/// A normal session for `user_id` (as a string, as generateJWT writes it).
pub fn session(secret: &str, user_id: i64) -> String {
    sign(
        secret,
        &json!({ "userId": user_id.to_string(), "userName": "t", "role": "user", "iat": now(), "exp": now() + 3600 }),
    )
}

pub fn with_audience(secret: &str, user_id: i64) -> String {
    sign(
        secret,
        &json!({ "userId": user_id.to_string(), "aud": "magic-link", "iat": now() }),
    )
}

pub fn expired(secret: &str, user_id: i64) -> String {
    sign(
        secret,
        &json!({ "userId": user_id.to_string(), "iat": now() - 7200, "exp": now() - 3600 }),
    )
}

pub fn bad_user_id(secret: &str) -> String {
    sign(secret, &json!({ "userId": "abc", "iat": now() }))
}
