//! The hierarchy reads against the in-memory store: access as OrgReadAccessService decides
//! it, and the order the old Prisma queries return.

mod support;

use organization::app::{hierarchy, locale, permissions, slug};
use organization::domain::errors::ReadError;
use support::MemoryStore;

/// 1 (root) > 2 > 4, 1 > 3; user 10 is ADMIN of 1, user 20 MEMBER of 2, user 30 of nothing.
fn store() -> MemoryStore {
    let mut s = MemoryStore::default();
    s.org(1, None, "/1")
        .org(2, Some(1), "/1/2")
        .org(3, Some(1), "/1/3")
        .org(4, Some(2), "/1/2/4")
        .named(2, "beta")
        .named(3, "Alpha")
        .member(1, 1, 10, "ADMIN")
        .member(2, 2, 20, "MEMBER");
    s
}

#[tokio::test]
async fn member_reads_own_org_and_inherited_admin_reads_child() {
    let s = store();
    let a = hierarchy::ancestors(&s, 2, 20).await.unwrap();
    assert_eq!(a.iter().map(|o| o.id).collect::<Vec<_>>(), vec![1]);
    let d = hierarchy::descendants(&s, 2, 10).await.unwrap();
    assert_eq!(d.iter().map(|o| o.id).collect::<Vec<_>>(), vec![4]);
}

#[tokio::test]
async fn children_sort_by_name_bytes() {
    let s = store();
    let c = hierarchy::children(&s, 1, 10).await.unwrap();
    // "Alpha" < "beta" in byte order (uppercase first), as SQLite's BINARY collation sorts.
    assert_eq!(c.iter().map(|o| o.id).collect::<Vec<_>>(), vec![3, 2]);
}

#[tokio::test]
async fn tree_nests_descendants() {
    let s = store();
    let t = hierarchy::tree(&s, 1, 10).await.unwrap();
    assert_eq!(t.org.id, 1);
    assert_eq!(
        t.children.iter().map(|c| c.org.id).collect::<Vec<_>>(),
        vec![2, 3]
    );
    assert_eq!(t.children[0].children[0].org.id, 4);
}

#[tokio::test]
async fn outsider_and_member_of_child_get_not_found() {
    let s = store();
    assert_eq!(
        hierarchy::tree(&s, 1, 30).await,
        Err(ReadError::OrganizationNotFound(1))
    );
    // A MEMBER of org 2 inherits nothing upward.
    assert_eq!(
        hierarchy::children(&s, 1, 20).await,
        Err(ReadError::OrganizationNotFound(1))
    );
}

#[tokio::test]
async fn inactive_target_is_readable_deleted_is_not() {
    let mut s = store();
    s.set(2, "Inactive", false);
    assert!(hierarchy::ancestors(&s, 2, 20).await.is_ok());
    s.set(2, "Active", true);
    assert_eq!(
        hierarchy::ancestors(&s, 2, 20).await,
        Err(ReadError::OrganizationNotFound(2))
    );
    // A deleted org drops out of its parent's lists.
    assert_eq!(hierarchy::children(&s, 1, 10).await.unwrap().len(), 1);
}

#[tokio::test]
async fn bad_settings_fail_before_the_role_check() {
    let mut s = store();
    s.settings(3, "{not json");
    // mapToDto runs inside the lookup, so even an outsider gets the settings error, not 404.
    let e = hierarchy::children(&s, 3, 30).await.unwrap_err();
    assert!(matches!(e, ReadError::InvalidSettings(_)));
    // One bad row in a list fails the whole read; "" and NULL read as defaults.
    let e = hierarchy::children(&s, 1, 10).await.unwrap_err();
    assert!(matches!(e, ReadError::InvalidSettings(_)));
    s.settings(3, "");
    assert_eq!(hierarchy::children(&s, 1, 10).await.unwrap().len(), 2);
}

#[tokio::test]
async fn slug_reads_follow_the_id_rules() {
    let mut s = store();
    assert!(!slug::check_slug(&s, "org-2").await.unwrap().available);
    assert!(slug::check_slug(&s, "org-99").await.unwrap().available);
    assert_eq!(slug::by_slug(&s, "org-2", 20).await.unwrap().id, 2);
    // The root's ADMIN reads a child by slug; an outsider and a missing slug are not found.
    assert_eq!(slug::by_slug(&s, "org-4", 10).await.unwrap().id, 4);
    let outsider = slug::by_slug(&s, "org-2", 30).await.unwrap_err();
    assert!(matches!(outsider, ReadError::OrganizationNotFound(2)));
    let missing = slug::by_slug(&s, "nope", 10).await.unwrap_err();
    assert_eq!(missing.wire(), ReadError::OrganizationNotFound(0).wire());
    // A deleted org frees its slug.
    s.set(3, "Active", true);
    assert!(slug::check_slug(&s, "org-3").await.unwrap().available);
}

#[tokio::test]
async fn locale_defaults_read_after_the_access_check() {
    let mut s = store();
    s.locales
        .insert(2, (Some("en".into()), Some("asia/saigon".into())));
    s.locales
        .insert(4, (Some("fr".into()), Some("+07:00".into())));
    let d = locale::locale_defaults(&s, 2, 20).await.unwrap();
    assert_eq!(
        (d.locale.as_deref(), d.time_zone.as_deref()),
        (Some("en"), Some("asia/saigon"))
    );
    let d = locale::locale_defaults(&s, 4, 10).await.unwrap();
    assert_eq!((d.locale, d.time_zone), (None, None));
    let e = locale::locale_defaults(&s, 2, 30).await.unwrap_err();
    assert!(matches!(e, ReadError::OrganizationNotFound(2)));
}

#[tokio::test]
async fn management_permissions_follow_the_role_and_root_owner() {
    let s = store();
    // The test store makes user 1 root owner of every org; user 10 is ADMIN of 1.
    let p = permissions::management_permissions(&s, 2, true, 10)
        .await
        .unwrap();
    assert!(!p.is_root_owner);
    assert_eq!(p.user_role.as_str(), "ADMIN");
    let member = permissions::management_permissions(&s, 2, true, 20)
        .await
        .unwrap();
    assert_eq!(member.user_role.as_str(), "MEMBER");
    let frac = permissions::management_permissions(&s, 2, false, 10)
        .await
        .unwrap_err();
    assert!(matches!(frac, ReadError::OrganizationNotFound(2)));
    let out = permissions::management_permissions(&s, 2, true, 30)
        .await
        .unwrap_err();
    assert!(matches!(out, ReadError::OrganizationNotFound(2)));
}
