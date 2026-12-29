//! Live Postgres checks for the bulk `jsonb_to_recordset` upserts, `ANY(bigint[])` id lookups,
//! `COLLATE "C"` range-join descendant scan, and `COUNT(*) OVER()` org-list paging.
//!
//! Marked `#[ignore]` so `cargo test` passes without Postgres. Run against a migrated database:
//!   DATABASE_URL=postgres://postgres@127.0.0.1/studio_api_test \
//!     cargo test -p studio-api --test pg_optimizations -- --ignored --test-threads=1

use app::platform::{PgReadStore, PgSyncSink};
use organization::port::{OrgListScope, OrgReadStore};
use organization::sync::{MemberRow, OrgRow, SyncSink, UserRow};

fn make_org(id: i64, path: &str, name: &str, updated_ms: i64) -> OrgRow {
    OrgRow {
        id,
        parent_id: None,
        path: path.into(),
        status: "Active".into(),
        is_deleted: 0,
        kind: "TEAM".into(),
        updated_ms,
        public_id: format!("pub-{id}"),
        name: name.into(),
        slug: format!("slug-{id}"),
        root_owner_id: 1,
        settings: None,
        deleted_at: None,
        created_at: "2026-12-01T00:00:00.000Z".into(),
        updated_at: "2026-12-01T00:00:00.000Z".into(),
        default_locale: None,
        default_time_zone: None,
        created_at_raw: Some("2026-12-01 00:00:00".into()),
    }
}

fn make_member(id: i64, org_id: i64, user_id: i64, role: &str, updated_at: &str) -> MemberRow {
    MemberRow {
        id,
        organization_id: org_id,
        user_id,
        role: role.into(),
        is_root_owner: false,
        joined_at: "2026-12-01T00:00:00.000Z".into(),
        deleted_at: None,
        created_at: "2026-12-01T00:00:00.000Z".into(),
        updated_at: updated_at.into(),
        updated_ms: 0,
    }
}

fn make_user(id: i64, email: &str, user_name: &str) -> UserRow {
    UserRow {
        id,
        email: email.into(),
        user_name: user_name.into(),
    }
}

#[tokio::test]
#[ignore = "requires live Postgres (DATABASE_URL)"]
async fn pg_bulk_upserts_and_org_queries() {
    let app = app::create();
    app.boot().await.expect("boot studio-api");
    app.scope(async || {
        let sink = PgSyncSink;
        let store = PgReadStore;

        // Empty slices are safe no-ops.
        sink.upsert_orgs(&[]).await.unwrap();
        sink.upsert_members(&[]).await.unwrap();
        sink.upsert_users(&[]).await.unwrap();
        assert!(store.org_nodes(&[]).await.unwrap().is_empty());
        assert!(store.descendant_nodes(&[]).await.unwrap().is_empty());

        // Chunk boundary (501 rows -> 500 + 1) plus duplicate ids, extreme i64s, and escaping.
        let mut orgs: Vec<OrgRow> = (1..=501)
            .map(|i| {
                let id = 9_100_000 + i;
                make_org(id, &format!("/{id}"), &format!("bulk-{i}"), 1_000)
            })
            .collect();
        let mut max_old = make_org(i64::MAX, "/999", "old-max", 1_000);
        max_old.settings = Some("null".into());
        let mut max_new = make_org(i64::MAX, "/999", "new-max", 2_000);
        max_new.settings = Some(r#"{"a":1,"b":"x\\y\nz"}"#.into());
        let mut min_row = make_org(i64::MIN, "/998", "min-org", 1_000);
        min_row.settings = Some(String::new());
        let mut tie_first = make_org(9_200_001, "/9200001", "first", 2_000);
        tie_first.created_at_raw = Some("2026-11-07 16:49:23".into());
        let mut tie_second = make_org(9_200_001, "/9200001", "second", 2_000);
        tie_second.created_at_raw = Some("2026-11-07 16:49:23".into());
        let desc_child = make_org(9_200_002, "/9200001/1", "child", 2_000);
        let desc_grand = make_org(9_200_003, "/9200001/1/2", "grand", 2_000);
        let mut desc_sys = make_org(9_200_004, "/9200001/3", "sys", 2_000);
        desc_sys.kind = "SYSTEM".into();
        let sibling_prefix = make_org(9_200_005, "/92000010", "sibling-10", 2_000);
        let sibling_child = make_org(9_200_006, "/92000010/1", "sibling-10-1", 2_000);
        let trailing_slash = make_org(9_200_007, "/9200001/", "slash", 2_000);
        let mut newer_then_older_hi = make_org(9_200_008, "/9200008", "hi", 3_000);
        newer_then_older_hi.created_at_raw = Some("2026-11-07T01:00:00.000+00:00".into());
        let newer_then_older_lo = make_org(9_200_008, "/9200008", "lo", 1_000);

        orgs.extend([
            max_old,
            max_new,
            min_row,
            tie_first,
            tie_second,
            desc_child,
            desc_grand,
            desc_sys,
            sibling_prefix,
            sibling_child,
            trailing_slash,
            newer_then_older_hi,
            newer_then_older_lo,
        ]);
        sink.upsert_orgs(&orgs).await.unwrap();

        // Stale update must not overwrite a newer stored row.
        sink.upsert_orgs(&[make_org(9_200_008, "/9200008", "stale", 500)])
            .await
            .unwrap();

        // Verify exact values read back through full_by_ids (ANY(bigint[])) and org_nodes.
        let got = store
            .orgs_by_ids_path_order(&[i64::MIN, i64::MAX, 9_200_001, 9_200_008, 9_100_501])
            .await
            .unwrap();
        assert_eq!(got.len(), 5);
        let by_id = |id: i64| got.iter().find(|o| o.id == id).unwrap();
        assert_eq!(by_id(i64::MIN).settings.as_deref(), Some(""));
        assert_eq!(by_id(i64::MAX).name, "new-max");
        assert_eq!(
            by_id(i64::MAX).settings.as_deref(),
            Some(r#"{"a":1,"b":"x\\y\nz"}"#)
        );
        assert_eq!(by_id(9_200_001).name, "second");
        assert_eq!(by_id(9_200_008).name, "hi");
        assert_eq!(by_id(9_100_501).name, "bulk-501");

        let nodes = store
            .org_nodes(&[i64::MIN, i64::MAX, 9_200_001])
            .await
            .unwrap();
        assert_eq!(nodes.len(), 3);

        // Descendant range join parity: excludes self, /92000010, /92000010/1, and SYSTEM;
        // deduplicates overlapping prefixes.
        let mut desc_ids: Vec<i64> = store
            .descendant_nodes(&["/9200001".into(), "/9200001/1".into()])
            .await
            .unwrap()
            .into_iter()
            .map(|n| n.id)
            .collect();
        desc_ids.sort_unstable();
        assert_eq!(desc_ids, vec![9_200_002, 9_200_003, 9_200_007]);

        // Users bulk upsert (501 + duplicate last-row-wins).
        let mut users: Vec<UserRow> = (1..=501)
            .map(|i| make_user(9_300_000 + i, &format!("u{i}@x.test"), &format!("U{i}")))
            .collect();
        users.push(make_user(9_300_501, "u501-new@x.test", "U501-New"));
        sink.upsert_users(&users).await.unwrap();

        // Members bulk upsert (501 + duplicates + stale guard).
        let mut members: Vec<MemberRow> = (1..=501)
            .map(|i| {
                make_member(
                    9_400_000 + i,
                    9_100_001,
                    9_300_001,
                    "MEMBER",
                    "2026-12-01T00:00:01.000Z",
                )
            })
            .collect();
        members.push(make_member(
            9_400_501,
            9_100_001,
            9_300_501,
            "ADMIN",
            "2026-12-01T00:00:02.000Z",
        ));
        members.push(make_member(
            9_400_501,
            9_100_001,
            9_300_501,
            "VIEWER",
            "2026-12-01T00:00:00.000Z",
        ));
        members.push(make_member(
            9_400_502,
            9_100_001,
            9_300_001,
            "MEMBER",
            "2026-12-01T00:00:02.000Z",
        ));
        members.push(make_member(
            9_400_502,
            9_100_001,
            9_300_001,
            "OWNER",
            "2026-12-01T00:00:02.000Z",
        ));
        sink.upsert_members(&members).await.unwrap();
        sink.upsert_members(&[make_member(
            9_400_501,
            9_100_001,
            9_300_501,
            "VIEWER",
            "2026-12-01T00:00:01.000Z",
        )])
        .await
        .unwrap();
        assert_eq!(
            store.member_by_id(9_400_501).await.unwrap().unwrap().role,
            "ADMIN"
        );
        assert_eq!(
            store.member_by_id(9_400_502).await.unwrap().unwrap().role,
            "OWNER"
        );
        assert_eq!(
            store
                .member_by_id(9_400_501)
                .await
                .unwrap()
                .unwrap()
                .user
                .user_name,
            "U501-New"
        );

        // page_ids window count, empty accessible, offset past end fallback, LIMIT 0 fallback,
        // and LIMIT NULL.
        let base_scope = |accessible: Vec<i64>, limit: Option<i64>, offset: i64| OrgListScope {
            user_id: 9_999_999,
            accessible,
            status: None,
            search: None,
            parent: None,
            root_only: false,
            include_deleted: false,
            limit,
            offset,
        };
        let (empty, total_empty) = store
            .list_orgs(&base_scope(vec![], Some(10), 0))
            .await
            .unwrap();
        assert!(empty.is_empty());
        assert_eq!(total_empty, 0);

        let scoped = vec![9_200_001, 9_200_002, 9_200_008];
        let (page, total) = store
            .list_orgs(&base_scope(scoped.clone(), Some(2), 0))
            .await
            .unwrap();
        assert_eq!(total, 3);
        assert_eq!(page[0].id, 9_200_002); // 2026-12-01 sorts before 2026-11-07
        assert_eq!(page[1].id, 9_200_008); // T form sorts before space form (9_200_001) under COLLATE "C"
        assert_eq!(page.len(), 2);

        let (past, total_past) = store
            .list_orgs(&base_scope(scoped.clone(), Some(2), 10))
            .await
            .unwrap();
        assert!(past.is_empty());
        assert_eq!(total_past, 3);

        let (zero, total_zero) = store
            .list_orgs(&base_scope(scoped.clone(), Some(0), 0))
            .await
            .unwrap();
        assert!(zero.is_empty());
        assert_eq!(total_zero, 3);

        let (all, total_all) = store.list_orgs(&base_scope(scoped, None, 0)).await.unwrap();
        assert_eq!(all.len(), 3);
        assert_eq!(total_all, 3);
    })
    .await;
}
