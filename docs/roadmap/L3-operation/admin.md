# L3 · admin: từng operation

[↑ L2: admin](../L2-module/admin.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (7)

- [ ] `GET /api/admin/characteristic-bases` · W5
- [ ] `GET /api/admin/characteristic-bases/{baseId}` · W5
- [ ] `GET /api/admin/skill-versions` · W5
- [ ] `GET /api/admin/skills` · W5
- [ ] `GET /api/admin/tool-versions` · W5
- [ ] `GET /notifications/` · W5
- [ ] `GET /notifications/stats` · W5

## Ghi (22)

- [ ] `POST /api/admin/characteristic-bases` · P2
- [ ] `PATCH /api/admin/characteristic-bases/{baseId}` · P2
- [ ] `PATCH /api/admin/characteristic-bases/{baseId}/deactivate` · P2
- [ ] `POST /api/admin/chat-org-repair/` · P2
- [ ] `POST /api/admin/skill-versions/{skillVersionPublicId}/review` · P2
- [ ] `POST /api/admin/skill-versions/{skillVersionPublicId}/tools` · P2
- [ ] `POST /api/admin/skills` · P2
- [ ] `POST /api/admin/skills/proposals/{id}/approve` · P2
- [ ] `PATCH /api/admin/skills/{id}/release` · P2
- [ ] `PATCH /api/admin/skills/{skillPublicId}` · P2
- [ ] `DELETE /api/admin/skills/{skillPublicId}` · P2
- [ ] `POST /api/admin/skills/{skillPublicId}/versions` · P2
- [ ] `POST /api/admin/tools` · P2
- [ ] `PATCH /api/admin/tools/{toolId}` · P2
- [ ] `PATCH /api/admin/tools/{toolId}/release` · P2
- [ ] `POST /api/admin/tools/{toolId}/versions` · P2
- [ ] `PATCH /api/admin/tools/{toolId}/versions/{versionId}/review` · P2
- [ ] `DELETE /api/admin/tools/{toolPublicId}` · P2
- [ ] `DELETE /notifications/` · P2
- [ ] `PUT /notifications/actions/executed` · P2
- [ ] `PUT /notifications/read` · P2
- [ ] `PUT /notifications/read-all` · P2
