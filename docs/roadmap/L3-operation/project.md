# L3 · project: từng operation

[↑ L2: project](../L2-module/project.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (10)

- [ ] `GET /projects/` · W2
- [ ] `GET /projects/organization-options` · W2
- [ ] `GET /projects/summary` · W2
- [ ] `GET /projects/{publicId}` · W2
- [ ] `GET /projects/{publicId}/agents` · W2
- [ ] `GET /projects/{publicId}/agents/coordinator` · W2
- [ ] `GET /projects/{publicId}/chats` · W2
- [ ] `GET /projects/{publicId}/cloudflare` · W2
- [ ] `GET /projects/{publicId}/organization` · W2
- [ ] `GET /projects/{publicId}/repositories` · W2

## Ghi (22)

- [ ] `POST /projects/` · P2
- [ ] `PUT /projects/{publicId}` · P2
- [ ] `DELETE /projects/{publicId}` · P2
- [ ] `POST /projects/{publicId}/agents` · P2
- [ ] `PATCH /projects/{publicId}/agents/coordinator` · P2
- [ ] `DELETE /projects/{publicId}/agents/{agentId}` · P2
- [ ] `PUT /projects/{publicId}/agents/{agentId}/coordinator` · P2
- [ ] `POST /projects/{publicId}/chats` · P2
- [ ] `PUT /projects/{publicId}/chats/{agentInstanceId}` · P2
- [ ] `DELETE /projects/{publicId}/chats/{agentInstanceId}` · P2
- [ ] `POST /projects/{publicId}/cloudflare` · P2
- [ ] `PUT /projects/{publicId}/github-sync` · P2
- [ ] `POST /projects/{publicId}/knowledge-bases` · P2
- [ ] `DELETE /projects/{publicId}/knowledge-bases/{knowledgeBaseId}` · P2
- [ ] `POST /projects/{publicId}/members` · P2
- [ ] `PUT /projects/{publicId}/members/org/{userId}` · P2
- [ ] `DELETE /projects/{publicId}/members/org/{userId}` · P2
- [ ] `PUT /projects/{publicId}/members/{userId}` · P2
- [ ] `DELETE /projects/{publicId}/members/{userId}` · P2
- [ ] `PUT /projects/{publicId}/organization` · P2
- [ ] `POST /projects/{publicId}/repositories` · P2
- [ ] `DELETE /projects/{publicId}/repositories/{repositoryId}` · P2
