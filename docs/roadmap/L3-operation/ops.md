# L3 · ops: từng operation

[↑ L2: ops](../L2-module/ops.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (23)

- [ ] `GET /v1/ops/audit` · W5
- [ ] `GET /v1/ops/instructions` · W5
- [ ] `GET /v1/ops/instructions/{instructionId}` · W5
- [ ] `GET /v1/ops/instructions/{instructionId}/audit` · W5
- [ ] `GET /v1/ops/migrations` · W5
- [ ] `GET /v1/ops/model-config` · W5
- [ ] `GET /v1/ops/model-config/catalog` · W5
- [ ] `GET /v1/ops/model-config/options` · W5
- [ ] `GET /v1/ops/model-config/plan-preview` · W5
- [ ] `GET /v1/ops/model-config/{scopeKey}/audit` · W5
- [ ] `GET /v1/ops/operational-values` · W5
- [ ] `GET /v1/ops/orgs` · W5
- [ ] `GET /v1/ops/orgs/{orgId}` · W5
- [ ] `GET /v1/ops/overview` · W5
- [ ] `GET /v1/ops/prompt-policy` · W5
- [ ] `GET /v1/ops/prompt-policy-insights` · W5
- [ ] `GET /v1/ops/prompt-policy-view` · W5
- [ ] `GET /v1/ops/prompt-policy/audit` · W5
- [ ] `GET /v1/ops/prompt-policy/versions` · W5
- [ ] `GET /v1/ops/prompt-policy/versions/{version}/preview` · W5
- [ ] `GET /v1/ops/secrets` · W5
- [ ] `GET /v1/ops/settings` · W5
- [ ] `GET /v1/ops/usage` · W5

## Ghi (17)

- [ ] `POST /v1/ops/instructions` · P2
- [ ] `POST /v1/ops/instructions/{instructionId}/rollback` · P2
- [ ] `POST /v1/ops/instructions/{instructionId}/versions/{version}/publish` · P2
- [ ] `POST /v1/ops/model-config/bulk-provider-switch` · P2
- [ ] `POST /v1/ops/model-config/publish` · P2
- [ ] `PUT /v1/ops/model-config/{scopeKey}` · P2
- [ ] `DELETE /v1/ops/model-config/{scopeKey}` · P2
- [ ] `POST /v1/ops/model-config/{scopeKey}/rollback` · P2
- [ ] `PUT /v1/ops/operational-values/{key}` · P2
- [ ] `POST /v1/ops/orgs/{orgId}/switch` · P2
- [ ] `POST /v1/ops/prompt-policy-insights/feedback` · P2
- [ ] `POST /v1/ops/prompt-policy-insights/refresh` · P2
- [ ] `POST /v1/ops/prompt-policy/drafts` · P2
- [ ] `POST /v1/ops/prompt-policy/preview` · P2
- [ ] `POST /v1/ops/prompt-policy/rollback` · P2
- [ ] `POST /v1/ops/prompt-policy/seed` · P2
- [ ] `POST /v1/ops/prompt-policy/versions/{version}/publish` · P2
