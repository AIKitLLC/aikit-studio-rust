//! A tiny HTTP client: GET with a token, answer as (status, JSON body).

use reqwest::header::{AUTHORIZATION, COOKIE};
use serde_json::Value;

pub struct Client {
    base: String,
    http: reqwest::Client,
}

pub enum Auth<'a> {
    None,
    Bearer(&'a str),
    /// The local (http) session cookie name of the old Worker.
    Cookie(&'a str),
}

impl Client {
    pub fn from_env() -> Self {
        Self {
            base: crate::env::var("BASE_URL"),
            http: reqwest::Client::new(),
        }
    }

    pub async fn get(&self, path: &str, auth: Auth<'_>) -> (u16, Value) {
        let mut req = self.http.get(format!("{}{}", self.base, path));
        req = match auth {
            Auth::None => req,
            Auth::Bearer(t) => req.header(AUTHORIZATION, format!("Bearer {t}")),
            Auth::Cookie(t) => req.header(COOKIE, format!("studio_session={t}")),
        };
        let res = req.send().await.expect("request");
        let status = res.status().as_u16();
        let text = res.text().await.expect("body");
        (
            status,
            serde_json::from_str(&text).unwrap_or(Value::String(text)),
        )
    }
}
