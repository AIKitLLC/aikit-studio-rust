//! GetOrgLocaleDefaults (7732475): loadReadable, then the two stored values read through
//! OrgLocaleDefaults.fromStored.

use super::access::store_err;
use super::hierarchy::load_readable;
use crate::domain::errors::ReadError;
use crate::domain::locale::LocaleDefaults;
use crate::port::OrgReadStore;

pub async fn locale_defaults<S: OrgReadStore>(
    store: &S,
    org_id: i64,
    user_id: i64,
) -> Result<LocaleDefaults, ReadError> {
    load_readable(store, org_id, user_id).await?;
    let (locale, time_zone) = store
        .org_locale_defaults(org_id)
        .await
        .map_err(store_err)?
        .ok_or(ReadError::OrganizationNotFound(org_id))?;
    Ok(LocaleDefaults::from_stored(
        locale.as_deref(),
        time_zone.as_deref(),
    ))
}
