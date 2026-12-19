# L3 · public-apps: từng operation

[↑ L2: public-apps](../L2-module/public-apps.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (32)

- [ ] `GET /public-apps/admin/apps` · W5
- [ ] `GET /public-apps/admin/apps/{slug}` · W5
- [ ] `GET /public-apps/admin/roles` · W5
- [ ] `GET /public-apps/apps/{slug}` · W5
- [ ] `GET /public-apps/consult/sessions/{id}` · W5
- [ ] `GET /public-apps/kits/drafts/{id}` · W5
- [ ] `GET /public-apps/kits/drafts/{id}/preview` · W5
- [ ] `GET /public-apps/me/app-requests` · W5
- [ ] `GET /public-apps/me/app-requests/{id}` · W5
- [ ] `GET /public-apps/me/app-requests/{id}/preview` · W5
- [ ] `GET /public-apps/me/apps/{slug}/customization` · W5
- [ ] `GET /public-apps/me/kits` · W5
- [ ] `GET /public-apps/me/kits/{slug}` · W5
- [ ] `GET /public-apps/me/kits/{slug}/contacts` · W5
- [ ] `GET /public-apps/me/kits/{slug}/deals` · W5
- [ ] `GET /public-apps/me/kits/{slug}/invoices` · W5
- [ ] `GET /public-apps/me/kits/{slug}/jobs` · W5
- [ ] `GET /public-apps/me/kits/{slug}/quotes` · W5
- [ ] `GET /public-apps/me/kits/{slug}/today` · W5
- [ ] `GET /public-apps/me/reports/{id}` · W5
- [ ] `GET /public-apps/me/results` · W5
- [ ] `GET /public-apps/me/runs` · W5
- [ ] `GET /public-apps/me/studio-access` · W5
- [ ] `GET /public-apps/offers` · W5
- [ ] `GET /public-apps/out/{partner}` · W5
- [ ] `GET /public-apps/q/{slug}` · W5
- [ ] `GET /public-apps/registry` · W5
- [ ] `GET /public-apps/reports/{id}/pdf` · W5
- [ ] `GET /public-apps/reports/{reportId}/csv` · W5
- [ ] `GET /public-apps/reports/{token}` · W5
- [ ] `GET /public-apps/tools` · W5
- [ ] `GET /public-apps/tools/{slug}` · W5

## Ghi (41)

- [ ] `POST /public-apps/admin/apps` · P2
- [ ] `POST /public-apps/admin/apps/{slug}/rollback` · P2
- [ ] `POST /public-apps/admin/apps/{slug}/versions` · P2
- [ ] `PUT /public-apps/admin/apps/{slug}/versions/{version}` · P2
- [ ] `POST /public-apps/admin/apps/{slug}/versions/{version}/publish` · P2
- [ ] `POST /public-apps/admin/controls` · P2
- [ ] `POST /public-apps/admin/roles` · P2
- [ ] `POST /public-apps/admin/roles/revoke` · P2
- [ ] `POST /public-apps/apps/{slug}/runs` · P2
- [ ] `POST /public-apps/auth/magic-link` · P2
- [ ] `POST /public-apps/auth/magic-link/consume` · P2
- [ ] `POST /public-apps/consult/sessions` · P2
- [ ] `POST /public-apps/consult/sessions/{id}/answers` · P2
- [ ] `POST /public-apps/consult/sessions/{id}/submit` · P2
- [ ] `POST /public-apps/events` · P2
- [ ] `POST /public-apps/gate/classify` · P2
- [ ] `POST /public-apps/kits/drafts` · P2
- [ ] `POST /public-apps/kits/drafts/{id}/answers` · P2
- [ ] `POST /public-apps/me/app-requests` · P2
- [ ] `POST /public-apps/me/app-requests/{id}/publish` · P2
- [ ] `POST /public-apps/me/app-requests/{id}/retry` · P2
- [ ] `POST /public-apps/me/app-requests/{id}/validate` · P2
- [ ] `PUT /public-apps/me/apps/{slug}/customization` · P2
- [ ] `POST /public-apps/me/claim` · P2
- [ ] `POST /public-apps/me/consent/withdraw` · P2
- [ ] `POST /public-apps/me/kits` · P2
- [ ] `POST /public-apps/me/kits/{slug}/contacts` · P2
- [ ] `POST /public-apps/me/kits/{slug}/deals/{id}/stage` · P2
- [ ] `POST /public-apps/me/kits/{slug}/invoices/{id}/payments` · P2
- [ ] `POST /public-apps/me/kits/{slug}/invoices/{id}/sent` · P2
- [ ] `POST /public-apps/me/kits/{slug}/jobs/{id}/cancel` · P2
- [ ] `POST /public-apps/me/kits/{slug}/jobs/{id}/finish` · P2
- [ ] `POST /public-apps/me/kits/{slug}/jobs/{id}/schedule` · P2
- [ ] `POST /public-apps/me/kits/{slug}/quotes/{id}/decision` · P2
- [ ] `POST /public-apps/me/templates/{slug}/copies` · P2
- [ ] `POST /public-apps/q/{slug}/quotes` · P2
- [ ] `POST /public-apps/runs/{runId}/email` · P2
- [ ] `POST /public-apps/runs/{runId}/report` · P2
- [ ] `POST /public-apps/tools/{slug}/run` · P2
- [ ] `POST /v1/orgs/{orgId}/apps` · P2
- [ ] `POST /v1/orgs/{orgId}/kits` · P2
