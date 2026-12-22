//! Copy rules against in-memory fakes: watermark paging, lookback catching a late commit,
//! idempotent re-runs, reconcile of hard deletes, and the safety stop.

use std::collections::BTreeMap;
use std::sync::Mutex;

use organization::sync::{
    ChangeTable, IdTable, MemberRow, OrgRow, SyncError, SyncSink, SyncSource, UserRow, Watermark,
    pull_once, reconcile_once,
};

#[derive(Default)]
struct Source {
    orgs: Mutex<Vec<OrgRow>>,
    members: Mutex<Vec<MemberRow>>,
    users: Mutex<Vec<UserRow>>,
}

fn org(id: i64, ms: i64) -> OrgRow {
    OrgRow {
        id,
        parent_id: None,
        path: format!("/{id}"),
        status: "Active".into(),
        is_deleted: 0,
        kind: "TEAM".into(),
        updated_ms: ms,
        public_id: format!("pub-{id}"),
        name: format!("org{id}"),
        slug: format!("org-{id}"),
        root_owner_id: 1,
        settings: None,
        deleted_at: None,
        created_at: "2026-12-01T00:00:00.000Z".into(),
        updated_at: "2026-12-01T00:00:00.000Z".into(),
        default_locale: None,
        default_time_zone: None,
        created_at_raw: None,
    }
}

fn member(id: i64, org: i64, user: i64, ms: i64) -> MemberRow {
    MemberRow {
        id,
        organization_id: org,
        user_id: user,
        role: "MEMBER".into(),
        is_root_owner: false,
        joined_at: "2026-12-19T00:00:00.000Z".into(),
        deleted_at: None,
        created_at: "2026-12-19T00:00:00.000Z".into(),
        updated_at: "2026-12-19T00:00:00.000Z".into(),
        updated_ms: ms,
    }
}

fn user(id: i64) -> UserRow {
    UserRow {
        id,
        email: format!("u{id}@x.test"),
        user_name: format!("U{id}"),
    }
}

fn after<T: Clone>(
    rows: &[T],
    key: impl Fn(&T) -> (i64, i64),
    wm: Watermark,
    limit: u32,
) -> Vec<T> {
    let mut v: Vec<T> = rows
        .iter()
        .filter(|r| key(r) > (wm.updated_ms, wm.id))
        .cloned()
        .collect();
    v.sort_by_key(|r| key(r));
    v.truncate(limit as usize);
    v
}

impl SyncSource for Source {
    async fn org_changes(&self, wm: Watermark, limit: u32) -> Result<Vec<OrgRow>, SyncError> {
        Ok(after(
            &self.orgs.lock().unwrap(),
            |r| (r.updated_ms, r.id),
            wm,
            limit,
        ))
    }
    async fn member_changes(&self, wm: Watermark, limit: u32) -> Result<Vec<MemberRow>, SyncError> {
        Ok(after(
            &self.members.lock().unwrap(),
            |r| (r.updated_ms, r.id),
            wm,
            limit,
        ))
    }
    async fn users_by_ids(&self, ids: &[i64]) -> Result<Vec<UserRow>, SyncError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .filter(|u| ids.contains(&u.id))
            .cloned()
            .collect())
    }
    async fn orgs_by_ids(&self, ids: &[i64]) -> Result<Vec<OrgRow>, SyncError> {
        Ok(self
            .orgs
            .lock()
            .unwrap()
            .iter()
            .filter(|r| ids.contains(&r.id))
            .cloned()
            .collect())
    }
    async fn members_by_ids(&self, ids: &[i64]) -> Result<Vec<MemberRow>, SyncError> {
        Ok(self
            .members
            .lock()
            .unwrap()
            .iter()
            .filter(|r| ids.contains(&r.id))
            .cloned()
            .collect())
    }
    async fn ids(&self, table: IdTable, after_id: i64, limit: u32) -> Result<Vec<i64>, SyncError> {
        let mut ids: Vec<i64> = match table {
            IdTable::Organization => self.orgs.lock().unwrap().iter().map(|r| r.id).collect(),
            IdTable::Member => self.members.lock().unwrap().iter().map(|r| r.id).collect(),
            IdTable::User => self.users.lock().unwrap().iter().map(|r| r.id).collect(),
        };
        ids.sort();
        Ok(ids
            .into_iter()
            .filter(|id| *id > after_id)
            .take(limit as usize)
            .collect())
    }
}

#[derive(Default)]
struct Sink {
    orgs: Mutex<BTreeMap<i64, OrgRow>>,
    members: Mutex<BTreeMap<i64, MemberRow>>,
    users: Mutex<BTreeMap<i64, UserRow>>,
    wms: Mutex<BTreeMap<&'static str, Watermark>>,
    done: Mutex<Option<i64>>,
}

impl SyncSink for Sink {
    async fn watermark(&self, t: ChangeTable) -> Result<Option<Watermark>, SyncError> {
        Ok(self.wms.lock().unwrap().get(t.as_str()).copied())
    }
    async fn save_watermark(&self, t: ChangeTable, wm: Watermark) -> Result<(), SyncError> {
        self.wms.lock().unwrap().insert(t.as_str(), wm);
        Ok(())
    }
    async fn upsert_orgs(&self, rows: &[OrgRow]) -> Result<(), SyncError> {
        rows.iter().for_each(|r| {
            self.orgs.lock().unwrap().insert(r.id, r.clone());
        });
        Ok(())
    }
    async fn upsert_members(&self, rows: &[MemberRow]) -> Result<(), SyncError> {
        rows.iter().for_each(|r| {
            self.members.lock().unwrap().insert(r.id, r.clone());
        });
        Ok(())
    }
    async fn upsert_users(&self, rows: &[UserRow]) -> Result<(), SyncError> {
        rows.iter().for_each(|r| {
            self.users.lock().unwrap().insert(r.id, r.clone());
        });
        Ok(())
    }
    async fn ids(&self, t: IdTable) -> Result<Vec<i64>, SyncError> {
        Ok(match t {
            IdTable::Organization => self.orgs.lock().unwrap().keys().copied().collect(),
            IdTable::Member => self.members.lock().unwrap().keys().copied().collect(),
            IdTable::User => self.users.lock().unwrap().keys().copied().collect(),
        })
    }
    async fn referenced_user_ids(&self) -> Result<Vec<i64>, SyncError> {
        Ok(self
            .members
            .lock()
            .unwrap()
            .values()
            .map(|m| m.user_id)
            .collect())
    }
    async fn mark_gone(&self, t: IdTable, ids: &[i64]) -> Result<(), SyncError> {
        match t {
            IdTable::Organization => ids.iter().for_each(|id| {
                if let Some(o) = self.orgs.lock().unwrap().get_mut(id) {
                    o.is_deleted = 1;
                }
            }),
            IdTable::Member => ids.iter().for_each(|id| {
                if let Some(m) = self.members.lock().unwrap().get_mut(id) {
                    m.deleted_at.get_or_insert_with(|| "gone".into());
                }
            }),
            IdTable::User => ids.iter().for_each(|id| {
                self.users.lock().unwrap().remove(id);
            }),
        }
        Ok(())
    }
    async fn mark_pull_done(&self, at_ms: i64) -> Result<(), SyncError> {
        *self.done.lock().unwrap() = Some(at_ms);
        Ok(())
    }
}

/// Realistic epoch ms (Dec 2026), so a lookback never runs below zero.
const BASE: i64 = 1_797_685_000_000;

fn seeded() -> Source {
    let s = Source::default();
    *s.orgs.lock().unwrap() = vec![org(1, BASE + 1_000), org(2, BASE + 2_000)];
    *s.members.lock().unwrap() = (0..5)
        .map(|i| member(10 + i, 1, 100 + i, BASE + 3_000 + i))
        .collect();
    *s.users.lock().unwrap() = (0..5).map(|i| user(100 + i)).collect();
    s
}

#[tokio::test]
async fn first_pull_copies_everything_in_pages_and_marks_done() {
    let (src, sink) = (seeded(), Sink::default());
    let r = pull_once(&src, &sink, 99, 0, 2).await.unwrap();
    assert_eq!((r.orgs, r.members, r.users), (2, 5, 5));
    assert_eq!(sink.members.lock().unwrap().len(), 5);
    assert_eq!(*sink.done.lock().unwrap(), Some(99));
    assert_eq!(
        sink.wms.lock().unwrap()["member"],
        Watermark {
            updated_ms: BASE + 3_004,
            id: 14
        }
    );
}

#[tokio::test]
async fn rerun_is_idempotent_and_watermark_never_moves_back() {
    let (src, sink) = (seeded(), Sink::default());
    pull_once(&src, &sink, 1, 0, 100).await.unwrap();
    pull_once(&src, &sink, 2, 0, 100).await.unwrap();
    assert_eq!(sink.members.lock().unwrap().len(), 5);
    assert_eq!(sink.wms.lock().unwrap()["member"].id, 14);
}

#[tokio::test]
async fn late_commit_behind_the_watermark_is_caught_by_lookback() {
    let (src, sink) = (seeded(), Sink::default());
    pull_once(&src, &sink, 1, 0, 100).await.unwrap();
    // A row stamped 2 minutes before the watermark commits after the first pull (ST-08).
    src.members
        .lock()
        .unwrap()
        .push(member(99, 1, 100, BASE + 3_004 - 120_000));
    pull_once(&src, &sink, 2, 0, 100).await.unwrap();
    assert!(sink.members.lock().unwrap().contains_key(&99));
}

#[tokio::test]
async fn a_soft_delete_is_copied_by_the_next_pull() {
    let (src, sink) = (seeded(), Sink::default());
    pull_once(&src, &sink, 1, 0, 100).await.unwrap();
    {
        let mut m = src.members.lock().unwrap();
        let row = m.iter_mut().find(|r| r.id == 12).unwrap();
        row.deleted_at = Some("2026-12-19T01:00:00.000Z".into());
        row.updated_ms = BASE + 9_000;
    }
    pull_once(&src, &sink, 2, 0, 100).await.unwrap();
    assert!(sink.members.lock().unwrap()[&12].deleted_at.is_some());
}

#[tokio::test]
async fn reconcile_finds_hard_deletes_and_refreshes_users() {
    let (src, sink) = (seeded(), Sink::default());
    pull_once(&src, &sink, 1, 0, 100).await.unwrap();
    // Org 2 deleted (no members), user 104 deleted with its membership (cascade), 101 renamed.
    src.orgs.lock().unwrap().retain(|o| o.id != 2);
    src.members.lock().unwrap().retain(|m| m.user_id != 104);
    src.users.lock().unwrap().retain(|u| u.id != 104);
    src.users
        .lock()
        .unwrap()
        .iter_mut()
        .find(|u| u.id == 101)
        .unwrap()
        .user_name = "Renamed".into();
    let r = reconcile_once(&src, &sink, 0.5).await.unwrap();
    assert_eq!(r.gone, [1, 1, 1]);
    assert_eq!(sink.orgs.lock().unwrap()[&2].is_deleted, 1);
    assert!(sink.members.lock().unwrap()[&14].deleted_at.is_some());
    assert!(!sink.users.lock().unwrap().contains_key(&104));
    assert_eq!(sink.users.lock().unwrap()[&101].user_name, "Renamed");
}

#[tokio::test]
async fn reconcile_refuses_to_wipe_the_read_model() {
    let (src, sink) = (seeded(), Sink::default());
    pull_once(&src, &sink, 1, 0, 100).await.unwrap();
    src.members.lock().unwrap().clear();
    assert!(reconcile_once(&src, &sink, 0.5).await.is_err());
    assert!(
        sink.members
            .lock()
            .unwrap()
            .values()
            .all(|m| m.deleted_at.is_none())
    );
}
