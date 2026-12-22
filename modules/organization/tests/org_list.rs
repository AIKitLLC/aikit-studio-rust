//! ListOrganizations against the in-memory store: who sees which org. Order, search and the
//! SQL corners are pinned by the contract tests on both backends instead.

mod support;

use organization::app::list_orgs::list_orgs;
use organization::domain::errors::ReadError;
use organization::domain::org_list::OrgListQuery;
use support::MemoryStore;

/// 1 (root) > 2 > 4, 1 > 3 (Inactive) > 5, 1 > 6 (AGENT), 9 (Inactive root).
/// User 10: ADMIN of 1, MEMBER of 9. User 20: MEMBER of 2. User 30: nothing.
fn store() -> MemoryStore {
    let mut s = MemoryStore::default();
    s.org(1, None, "/1")
        .org(2, Some(1), "/1/2")
        .org(3, Some(1), "/1/3")
        .org(4, Some(2), "/1/2/4")
        .org(5, Some(3), "/1/3/5")
        .org(6, Some(1), "/1/6")
        .org(9, None, "/9")
        .set(3, "Inactive", false)
        .set(9, "Inactive", false)
        .kind(6, "AGENT")
        .member(1, 1, 10, "ADMIN")
        .member(2, 9, 10, "MEMBER")
        .member(3, 2, 20, "MEMBER");
    s
}

async fn ids(s: &MemoryStore, user: Option<i64>, q: OrgListQuery) -> Vec<i64> {
    let page = list_orgs(s, user, &q).await.unwrap();
    page.orgs.iter().map(|o| o.id).collect()
}

#[tokio::test]
async fn admin_sees_active_descendants_and_direct_memberships() {
    let got = ids(&store(), Some(10), OrgListQuery::default()).await;
    // 3 and 5: inactive chain; 6: AGENT; 9: inactive, but a live direct membership.
    assert_eq!(got, vec![1, 2, 4, 9]);
}

#[tokio::test]
async fn member_sees_only_their_own_org() {
    assert_eq!(
        ids(&store(), Some(20), OrgListQuery::default()).await,
        vec![2]
    );
    assert!(
        ids(&store(), Some(30), OrgListQuery::default())
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn a_claim_that_is_not_a_whole_id_sees_nothing() {
    let page = list_orgs(&store(), None, &OrgListQuery::default())
        .await
        .unwrap();
    assert_eq!((page.orgs.len(), page.total), (0, 0));
}

#[tokio::test]
async fn filters_narrow_the_scope() {
    let root = OrgListQuery {
        root_only: true,
        ..Default::default()
    };
    assert_eq!(ids(&store(), Some(10), root).await, vec![1, 9]);
    let under_one = OrgListQuery {
        parent_id: Some(1.0),
        ..Default::default()
    };
    assert_eq!(ids(&store(), Some(10), under_one).await, vec![2]);
    let inactive = OrgListQuery {
        status: Some("Inactive"),
        ..Default::default()
    };
    assert_eq!(ids(&store(), Some(10), inactive).await, vec![9]);
}

#[tokio::test]
async fn deleted_orgs_show_only_when_asked() {
    let mut s = store();
    s.set(9, "Inactive", true);
    assert_eq!(
        ids(&s, Some(10), OrgListQuery::default()).await,
        vec![1, 2, 4]
    );
    let with_deleted = OrgListQuery {
        include_deleted: true,
        ..Default::default()
    };
    assert_eq!(ids(&s, Some(10), with_deleted).await, vec![1, 2, 4, 9]);
}

#[tokio::test]
async fn a_limit_sqlite_cannot_bind_fails_the_read() {
    let q = OrgListQuery {
        limit: Some(2.5),
        ..Default::default()
    };
    let out = list_orgs(&store(), Some(10), &q).await.unwrap_err();
    assert!(matches!(out, ReadError::Store(_)));
}

#[tokio::test]
async fn one_bad_settings_row_fails_the_page() {
    let mut s = store();
    s.settings(2, "{not json");
    let out = list_orgs(&s, Some(10), &OrgListQuery::default())
        .await
        .unwrap_err();
    assert!(matches!(out, ReadError::InvalidSettings(_)));
}
