# L3 · templates: từng operation

[↑ L2: templates](../L2-module/templates.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (3)

- [ ] `GET /v1/orgs/{orgId}/template-clones/{cloneId}` · W3
- [ ] `GET /v1/orgs/{orgId}/templates` · W3
- [ ] `GET /v1/orgs/{orgId}/templates/{templateId}` · W3

## Ghi (10)

- [ ] `POST /v1/orgs/{orgId}/templates` · P2
- [ ] `PUT /v1/orgs/{orgId}/templates/{templateId}/grants/{granteeOrgId}` · P2
- [ ] `DELETE /v1/orgs/{orgId}/templates/{templateId}/grants/{granteeOrgId}` · P2
- [ ] `PUT /v1/orgs/{orgId}/templates/{templateId}/scope` · P2
- [ ] `POST /v1/orgs/{orgId}/templates/{templateId}/versions` · P2
- [ ] `PATCH /v1/orgs/{orgId}/templates/{templateId}/versions/{versionId}` · P2
- [ ] `POST /v1/orgs/{orgId}/templates/{templateId}/versions/{versionId}/clone` · P2
- [ ] `POST /v1/orgs/{orgId}/templates/{templateId}/versions/{versionId}/deprecate` · P2
- [ ] `POST /v1/orgs/{orgId}/templates/{templateId}/versions/{versionId}/review` · P2
- [ ] `POST /v1/orgs/{orgId}/templates/{templateId}/versions/{versionId}/submit` · P2
