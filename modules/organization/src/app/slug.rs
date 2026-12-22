//! The two slug reads of the old organization routes (7732475): CheckSlugAvailability and
//! GetOrganizationBySlug. WHY together: both read only the org table by slug, and the second
//! reuses loadReadable's access rule.

use super::access::store_err;
use super::hierarchy::assert_can_read;
use crate::domain::errors::ReadError;
use crate::domain::org::OrgView;
use crate::port::OrgReadStore;

/// CheckSlugAvailabilityResultDto. Any not deleted org with the slug makes it taken; the old
/// use case does not look at the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlugCheck {
    pub available: bool,
}

impl SlugCheck {
    /// The `reason` the old use case adds when the slug is taken.
    pub const TAKEN: &'static str = "Slug is already taken";
}

pub async fn check_slug<S: OrgReadStore>(store: &S, slug: &str) -> Result<SlugCheck, ReadError> {
    let taken = store.slug_taken(slug).await.map_err(store_err)?;
    Ok(SlugCheck { available: !taken })
}

/// GetOrganizationBySlug: find the org, then the same read check as by id.
pub async fn by_slug<S: OrgReadStore>(
    store: &S,
    slug: &str,
    user_id: i64,
) -> Result<OrgView, ReadError> {
    let org = store
        .org_by_slug(slug)
        .await
        .map_err(store_err)?
        .ok_or_else(|| ReadError::SlugNotFound(slug.to_owned()))?;
    assert_can_read(store, org, user_id).await
}
