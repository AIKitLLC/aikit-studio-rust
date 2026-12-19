//! The read use cases against an in-memory store: who may read, and what a caller with no
//! role sees (ORG-HR-04). Cases mirror lumilink-be ListOrganizationMembers / GetMemberById.

mod support;

use organization::app::{effective_role_in, get_member, list_members};
use organization::domain::errors::ReadError;
use organization::domain::role::MemberRole;
use organization::port::ListMembersQuery;
use support::MemoryStore;

fn query(org: i64, page: u64, limit: u64) -> ListMembersQuery {
    ListMembersQuery {
        organization_id: org,
        role: None,
        search: None,
        page,
        limit,
    }
}

fn two_level() -> MemoryStore {
    let mut s = MemoryStore::default();
    s.org(1, None, "/1").org(2, Some(1), "/1/2");
    s.member(10, 1, 100, "OWNER").member(11, 1, 101, "MEMBER");
    s.member(20, 2, 200, "VIEWER")
        .member(21, 2, 201, "MEMBER")
        .member(22, 2, 202, "MEMBER");
    s
}

#[tokio::test]
async fn a_member_lists_their_org_with_paging() {
    let s = two_level();
    let page = list_members(&s, &query(2, 1, 2), 200).await.unwrap();
    assert_eq!(
        page.data.iter().map(|m| m.id).collect::<Vec<_>>(),
        vec![20, 21]
    );
    assert_eq!(
        (page.total, page.page, page.limit, page.total_pages),
        (3, 1, 2, 2)
    );
}

#[tokio::test]
async fn parent_owner_inherits_access_but_parent_member_does_not() {
    let s = two_level();
    assert_eq!(
        effective_role_in(&s, 2, 100).await.unwrap(),
        Some(MemberRole::Owner)
    );
    assert!(list_members(&s, &query(2, 1, 20), 100).await.is_ok());
    assert_eq!(
        list_members(&s, &query(2, 1, 20), 101).await,
        Err(ReadError::OrganizationNotFound(2))
    );
}

#[tokio::test]
async fn outsider_and_unknown_org_get_the_same_404() {
    let s = two_level();
    let outsider = list_members(&s, &query(1, 1, 20), 999).await.unwrap_err();
    let unknown = list_members(&s, &query(77, 1, 20), 100).await.unwrap_err();
    assert_eq!(outsider.wire(), unknown.wire());
    assert_eq!(outsider.wire().code, Some("ORG_NOT_FOUND"));
}

#[tokio::test]
async fn removed_member_loses_access() {
    let mut s = two_level();
    s.members
        .iter_mut()
        .find(|m| m.id == 21)
        .unwrap()
        .deleted_at = Some("2026-12-02T00:00:00.000Z".into());
    assert_eq!(
        list_members(&s, &query(2, 1, 20), 201).await,
        Err(ReadError::OrganizationNotFound(2))
    );
    assert_eq!(
        list_members(&s, &query(2, 1, 20), 200).await.unwrap().total,
        2
    );
}

#[tokio::test]
async fn inactive_org_is_not_found_even_for_its_owner() {
    let mut s = two_level();
    s.orgs.iter_mut().find(|(n, _)| n.id == 1).unwrap().0.status = "Inactive".into();
    assert_eq!(
        list_members(&s, &query(1, 1, 20), 100).await,
        Err(ReadError::OrganizationNotFound(1))
    );
    // An inactive parent passes nothing down; the child's own members still read it.
    assert!(list_members(&s, &query(2, 1, 20), 100).await.is_err());
    assert!(list_members(&s, &query(2, 1, 20), 200).await.is_ok());
}

#[tokio::test]
async fn legacy_role_grants_nothing_but_is_still_listed() {
    let mut s = two_level();
    s.member(23, 2, 203, "LEGACY");
    assert!(list_members(&s, &query(2, 1, 20), 203).await.is_err());
    let page = list_members(&s, &query(2, 1, 20), 200).await.unwrap();
    assert!(page.data.iter().any(|m| m.role == "LEGACY"));
}

#[tokio::test]
async fn get_member_checks_access_then_org_of_the_member() {
    let s = two_level();
    assert_eq!(get_member(&s, 2, 21, 200).await.unwrap().user_id, 201);
    // A member of org 1 asked for under org 2: not found, not forbidden.
    assert_eq!(
        get_member(&s, 2, 11, 200).await,
        Err(ReadError::MemberNotFound)
    );
    assert_eq!(
        get_member(&s, 2, 999, 200).await,
        Err(ReadError::MemberNotFound)
    );
    assert_eq!(
        get_member(&s, 1, 10, 200).await,
        Err(ReadError::OrganizationNotFound(1))
    );
}

#[tokio::test]
async fn empty_org_page_has_zero_pages() {
    let mut s = MemoryStore::default();
    s.org(5, None, "/5").member(50, 5, 500, "OWNER");
    let page = list_members(&s, &query(5, 3, 20), 500).await.unwrap();
    assert!(page.data.is_empty());
    assert_eq!((page.total, page.total_pages), (1, 1));
}
