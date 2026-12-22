use crate::domain::accessible::{DescendantNode, DirectRole};
use crate::domain::lineage::OrgNode;
use crate::domain::org::OrgView;
use crate::domain::role::MemberRole;
use crate::domain::views::MemberView;

/// A storage failure. The message is for logs only and never reaches the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(pub String);

/// One page of a member list, already validated (`page >= 1`, `1 <= limit <= 100`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListMembersQuery {
    pub organization_id: i64,
    pub role: Option<MemberRole>,
    /// Lower-cased before it reaches the store, as the old query service does.
    pub search: Option<String>,
    pub page: u64,
    pub limit: u64,
}

/// One page of GET /organizations (getOrganizations, scoped branch), filters already reduced
/// to what SQL needs (domain/org_list.rs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgListScope {
    pub user_id: i64,
    /// Orgs from `findAccessibleUserOrgRoles`; a live direct membership also qualifies.
    pub accessible: Vec<i64>,
    pub status: Option<&'static str>,
    /// `%text%`, wildcards escaped with `\`, ASCII lower case; matched on name or slug.
    pub search: Option<String>,
    /// `Some(None)`: a parentId filter that no whole id can match.
    pub parent: Option<Option<i64>>,
    pub root_only: bool,
    pub include_deleted: bool,
    /// `None`: every row (a negative LIMIT).
    pub limit: Option<i64>,
    pub offset: i64,
}

/// `(defaultLocale, defaultTimeZone)` as D1 stores them.
pub type StoredLocale = (Option<String>, Option<String>);

/// Read access to organizations and members.
///
/// WHY generic and not `dyn`: async fns in traits are not object safe; the HTTP adapter
/// knows its one store at compile time, so static dispatch costs nothing.
pub trait OrgReadStore {
    /// The `path` of one org, if the row exists (deleted or not).
    fn org_path(
        &self,
        org_id: i64,
    ) -> impl Future<Output = Result<Option<String>, StoreError>> + Send;

    /// The walk columns of these orgs. Missing ids are left out.
    fn org_nodes(
        &self,
        ids: &[i64],
    ) -> impl Future<Output = Result<Vec<OrgNode>, StoreError>> + Send;

    /// The user's not deleted memberships with a valid role in these orgs.
    fn active_memberships(
        &self,
        org_ids: &[i64],
        user_id: i64,
    ) -> impl Future<Output = Result<Vec<(i64, MemberRole)>, StoreError>> + Send;

    /// Not deleted members of one org, oldest first, with the total that matches the filters.
    fn list_members(
        &self,
        query: &ListMembersQuery,
    ) -> impl Future<Output = Result<(Vec<MemberView>, u64), StoreError>> + Send;

    /// One member by id, not deleted, in any org.
    fn member_by_id(
        &self,
        member_id: i64,
    ) -> impl Future<Output = Result<Option<MemberView>, StoreError>> + Send;

    /// One org by id, not soft-deleted (getOrganizationById with includeDeleted false).
    fn org_by_id(
        &self,
        org_id: i64,
    ) -> impl Future<Output = Result<Option<OrgView>, StoreError>> + Send;

    /// Not deleted orgs with these ids, in byte order of `path` (getAncestors).
    fn orgs_by_ids_path_order(
        &self,
        ids: &[i64],
    ) -> impl Future<Output = Result<Vec<OrgView>, StoreError>> + Send;

    /// Not deleted direct children, in byte order of `name`, then id (getChildren).
    fn org_children(
        &self,
        parent_id: i64,
    ) -> impl Future<Output = Result<Vec<OrgView>, StoreError>> + Send;

    /// Not deleted orgs whose path starts with `path + "/"`, in byte order of `path`
    /// (getDescendants).
    fn org_descendants(
        &self,
        path: &str,
    ) -> impl Future<Output = Result<Vec<OrgView>, StoreError>> + Send;

    /// One not deleted org by slug (getOrganizationBySlug with includeDeleted false).
    fn org_by_slug(
        &self,
        slug: &str,
    ) -> impl Future<Output = Result<Option<OrgView>, StoreError>> + Send;

    /// Whether a not deleted org holds this slug (existsBySlug).
    fn slug_taken(&self, slug: &str) -> impl Future<Output = Result<bool, StoreError>> + Send;

    /// The stored (defaultLocale, defaultTimeZone) of a not deleted org
    /// (PrismaOrgLocaleDefaultsRepository.find); `None` when no such org.
    fn org_locale_defaults(
        &self,
        org_id: i64,
    ) -> impl Future<Output = Result<Option<StoredLocale>, StoreError>> + Send;

    /// The user's live memberships with a known role in not deleted, Active, non-SYSTEM orgs
    /// (the first query of findAccessibleUserOrgRoles).
    fn direct_roles(
        &self,
        user_id: i64,
    ) -> impl Future<Output = Result<Vec<DirectRole>, StoreError>> + Send;

    /// Non-SYSTEM orgs whose path starts with one of these paths plus "/" (its second query).
    fn descendant_nodes(
        &self,
        paths: &[String],
    ) -> impl Future<Output = Result<Vec<DescendantNode>, StoreError>> + Send;

    /// One page of the org list, newest first by D1's createdAt text, and the total.
    fn list_orgs(
        &self,
        scope: &OrgListScope,
    ) -> impl Future<Output = Result<(Vec<OrgView>, u64), StoreError>> + Send;
}
