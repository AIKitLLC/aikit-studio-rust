//! `SyncSource` over the organization-read-sync Worker. Each request is signed with
//! HMAC-SHA256 over `${ts}\nGET\n${path}?${query}` (workers/organization-read-sync/src/auth.ts).
//! The query string is built here byte for byte, because the signature covers it.

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client;
use organization::sync::{IdTable, MemberRow, OrgRow, SyncError, SyncSource, UserRow, Watermark};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha2::Sha256;

use super::clock::now_ms;

pub struct HttpSyncSource {
    base: String,
    key: Vec<u8>,
}

impl HttpSyncSource {
    pub fn new(base: &str, key: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').to_owned(),
            key: key.as_bytes().to_vec(),
        }
    }

    fn sign(&self, ts: i64, path_and_query: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.key).expect("HMAC takes any key length");
        mac.update(format!("{ts}\nGET\n{path_and_query}").as_bytes());
        mac.finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    async fn get<T: DeserializeOwned>(&self, path_and_query: &str) -> Result<T, SyncError> {
        let ts = now_ms();
        let sig = self.sign(ts, path_and_query);
        let res = client::get(format!("{}{path_and_query}", self.base))
            .header("x-sync-time", ts.to_string())
            .header("x-sync-signature", sig)
            .accept_json()
            .await
            .map_err(|e| SyncError(format!("sync worker unreachable: {e}")))?;
        if res.status() != 200 {
            return Err(SyncError(format!(
                "sync worker answered {} for {path_and_query}",
                res.status()
            )));
        }
        res.json::<T>()
            .map_err(|e| SyncError(format!("sync worker body: {e}")))
    }
}

fn csv(ids: &[i64]) -> String {
    ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

#[derive(Deserialize)]
struct Rows<T> {
    rows: Vec<T>,
}

#[derive(Deserialize)]
struct Ids {
    ids: Vec<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OrgWire {
    id: i64,
    parent_id: Option<i64>,
    path: String,
    status: String,
    is_deleted: i64,
    kind: String,
    updated_ms: i64,
    public_id: String,
    name: String,
    slug: String,
    root_owner_id: i64,
    settings: Option<String>,
    deleted_at: Option<String>,
    created_at: String,
    updated_at: String,
    // Absent from a Worker built before W1-c2: read as not set.
    #[serde(default)]
    default_locale: Option<String>,
    #[serde(default)]
    default_time_zone: Option<String>,
    // Absent from a Worker built before W1-c4: the list then sorts that row last.
    #[serde(default)]
    created_at_raw: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MemberWire {
    id: i64,
    organization_id: i64,
    user_id: i64,
    role: String,
    /// D1 stores Prisma booleans as 0/1.
    is_root_owner: i64,
    joined_at: String,
    deleted_at: Option<String>,
    created_at: String,
    updated_at: String,
    updated_ms: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserWire {
    id: i64,
    email: String,
    user_name: String,
}

impl From<OrgWire> for OrgRow {
    fn from(w: OrgWire) -> Self {
        OrgRow {
            id: w.id,
            parent_id: w.parent_id,
            path: w.path,
            status: w.status,
            is_deleted: w.is_deleted,
            kind: w.kind,
            updated_ms: w.updated_ms,
            public_id: w.public_id,
            name: w.name,
            slug: w.slug,
            root_owner_id: w.root_owner_id,
            settings: w.settings,
            deleted_at: w.deleted_at,
            created_at: w.created_at,
            updated_at: w.updated_at,
            default_locale: w.default_locale,
            default_time_zone: w.default_time_zone,
            created_at_raw: w.created_at_raw,
        }
    }
}

impl From<MemberWire> for MemberRow {
    fn from(w: MemberWire) -> Self {
        MemberRow {
            id: w.id,
            organization_id: w.organization_id,
            user_id: w.user_id,
            role: w.role,
            is_root_owner: w.is_root_owner != 0,
            joined_at: w.joined_at,
            deleted_at: w.deleted_at,
            created_at: w.created_at,
            updated_at: w.updated_at,
            updated_ms: w.updated_ms,
        }
    }
}

impl From<UserWire> for UserRow {
    fn from(w: UserWire) -> Self {
        UserRow {
            id: w.id,
            email: w.email,
            user_name: w.user_name,
        }
    }
}

impl SyncSource for HttpSyncSource {
    async fn org_changes(&self, after: Watermark, limit: u32) -> Result<Vec<OrgRow>, SyncError> {
        let path = format!(
            "/v1/changes?table=organization&after_ms={}&after_id={}&limit={limit}",
            after.updated_ms, after.id
        );
        Ok(self
            .get::<Rows<OrgWire>>(&path)
            .await?
            .rows
            .into_iter()
            .map(Into::into)
            .collect())
    }

    async fn member_changes(
        &self,
        after: Watermark,
        limit: u32,
    ) -> Result<Vec<MemberRow>, SyncError> {
        let path = format!(
            "/v1/changes?table=member&after_ms={}&after_id={}&limit={limit}",
            after.updated_ms, after.id
        );
        Ok(self
            .get::<Rows<MemberWire>>(&path)
            .await?
            .rows
            .into_iter()
            .map(Into::into)
            .collect())
    }

    async fn users_by_ids(&self, ids: &[i64]) -> Result<Vec<UserRow>, SyncError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let path = format!("/v1/rows?table=user&ids={}", csv(ids));
        Ok(self
            .get::<Rows<UserWire>>(&path)
            .await?
            .rows
            .into_iter()
            .map(Into::into)
            .collect())
    }

    async fn orgs_by_ids(&self, ids: &[i64]) -> Result<Vec<OrgRow>, SyncError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let path = format!("/v1/rows?table=organization&ids={}", csv(ids));
        Ok(self
            .get::<Rows<OrgWire>>(&path)
            .await?
            .rows
            .into_iter()
            .map(Into::into)
            .collect())
    }

    async fn members_by_ids(&self, ids: &[i64]) -> Result<Vec<MemberRow>, SyncError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let path = format!("/v1/rows?table=member&ids={}", csv(ids));
        Ok(self
            .get::<Rows<MemberWire>>(&path)
            .await?
            .rows
            .into_iter()
            .map(Into::into)
            .collect())
    }

    async fn ids(&self, table: IdTable, after_id: i64, limit: u32) -> Result<Vec<i64>, SyncError> {
        let path = format!(
            "/v1/ids?table={}&after_id={after_id}&limit={limit}",
            table.as_str()
        );
        Ok(self.get::<Ids>(&path).await?.ids)
    }
}
