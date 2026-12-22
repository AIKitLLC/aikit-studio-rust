//! Routes in this file get the `/api` prefix. Paths copy the old backend's exactly
//! (operations.json), so the gateway can send a path here without rewriting it.

use laravel::prelude::*;

use crate::http::handlers::{hierarchy, locale, members, org_list, permissions, slug};

pub fn routes(route: &mut Router) {
    route.get("/v1/organizations", org_list::index);
    route.get("/v1/organizations/{org_id}/members", members::index);
    route.get(
        "/v1/organizations/{org_id}/members/{member_id}",
        members::show,
    );
    route.get("/v1/organizations/check-slug", slug::check);
    route.get("/v1/organizations/slug/{slug}", slug::show);
    route.get("/v1/organizations/{org_id}/ancestors", hierarchy::ancestors);
    route.get("/v1/organizations/{org_id}/children", hierarchy::children);
    route.get(
        "/v1/organizations/{org_id}/descendants",
        hierarchy::descendants,
    );
    route.get("/v1/organizations/{org_id}/tree", hierarchy::tree);
    route.get("/v1/organizations/{org_id}/locale-defaults", locale::show);
    route.get(
        "/v1/organizations/{org_id}/management-permissions",
        permissions::show,
    );
}
