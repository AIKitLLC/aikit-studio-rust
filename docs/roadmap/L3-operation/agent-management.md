# L3 · agent-management: từng operation

[↑ L2: agent-management](../L2-module/agent-management.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (12)

- [ ] `GET /agent-management/` · W2
- [ ] `GET /agent-management/agents/{agentId}/executable-skills` · W2
- [ ] `GET /agent-management/characteristics` · W2
- [ ] `GET /agent-management/current-agent` · W2
- [ ] `GET /agent-management/instances` · W2
- [ ] `GET /agent-management/skills` · W2
- [ ] `GET /agent-management/stats` · W2
- [ ] `GET /agent-management/{agentId}` · W2
- [ ] `GET /agent-management/{agentId}/characteristics` · W2
- [ ] `GET /v1/orgs/{orgId}/agent-entity-types` · W2
- [ ] `GET /v1/orgs/{orgId}/personas` · W2
- [ ] `GET /v1/orgs/{orgId}/personas/{personaId}` · W2

## Ghi (23)

- [ ] `POST /agent-management/` · P2
- [ ] `POST /agent-management/agents/{agentId}/propose-skill` · P2
- [ ] `PATCH /agent-management/agents/{agentId}/skills` · P2
- [ ] `POST /agent-management/characteristics` · P2
- [ ] `PATCH /agent-management/current-agent` · P2
- [ ] `POST /agent-management/instances` · P2
- [ ] `DELETE /agent-management/instances/{agentInstanceId}` · P2
- [ ] `PATCH /agent-management/instances/{agentInstanceId}` · P2
- [ ] `POST /agent-management/memories` · P2
- [ ] `PATCH /agent-management/{agentId}` · P2
- [ ] `DELETE /agent-management/{agentId}` · P2
- [ ] `PATCH /agent-management/{agentId}/characteristics` · P2
- [ ] `PATCH /agent-management/{agentId}/organization` · P2
- [ ] `PATCH /agent-management/{agentId}/status` · P2
- [ ] `PUT /v1/agents/{agentId}/builtin-skills` · P2
- [ ] `PUT /v1/orgs/{orgId}/agent-entity-types` · P2
- [ ] `POST /v1/orgs/{orgId}/personas` · P2
- [ ] `PATCH /v1/orgs/{orgId}/personas/{personaId}` · P2
- [ ] `DELETE /v1/orgs/{orgId}/personas/{personaId}` · P2
- [ ] `PUT /v1/orgs/{orgId}/personas/{personaId}/agents/{agentId}` · P2
- [ ] `POST /v1/orgs/{orgId}/personas/{personaId}/clones` · P2
- [ ] `PUT /v1/orgs/{orgId}/personas/{personaId}/grants/{granteeOrgId}` · P2
- [ ] `DELETE /v1/orgs/{orgId}/personas/{personaId}/grants/{granteeOrgId}` · P2
