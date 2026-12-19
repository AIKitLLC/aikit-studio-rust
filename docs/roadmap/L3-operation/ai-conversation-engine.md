# L3 · ai-conversation-engine: từng operation

[↑ L2: ai-conversation-engine](../L2-module/ai-conversation-engine.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (27)

- [ ] `GET /agents/my-chat/{name}` · W4
- [ ] `GET /agents/my-chat/{name}/get-messages` · W4
- [ ] `GET /chat-session-groups/` · W4
- [ ] `GET /chat-session-groups/sessions/grouped` · W4
- [ ] `GET /chat-session-groups/{publicId}` · W4
- [ ] `GET /chat-sessions/` · W4
- [ ] `GET /chat-sessions/by-agent/{agentIdentifier}` · W4
- [ ] `GET /chat-sessions/event/{id}` · W4
- [ ] `GET /chat-sessions/project/{projectId}` · W4
- [ ] `GET /chat-sessions/recent/{limit}` · W4
- [ ] `GET /chat-sessions/share/{shareId}/preview` · W4
- [ ] `GET /chat-sessions/stats/event/{eventId}` · W4
- [ ] `GET /chat-sessions/{sessionId}` · W4
- [ ] `GET /chat-sessions/{sessionId}/agent-state` · W4
- [ ] `GET /chat-sessions/{sessionId}/background-tasks` · W4
- [ ] `GET /chat-sessions/{sessionId}/background-tasks/{taskId}` · W4
- [ ] `GET /chat-sessions/{sessionId}/messages` · W4
- [ ] `GET /chat-sessions/{sessionId}/share-link` · W4
- [ ] `GET /chat-sessions/{sessionId}/subagents` · W4
- [ ] `GET /studio-approvals/` · W4
- [ ] `GET /v1/evals/label-sets` · W4
- [ ] `GET /v1/evals/label-sets/{labelSetId}` · W4
- [ ] `GET /v1/evals/label-sets/{labelSetId}/examples` · W4
- [ ] `GET /v1/evals/label-sets/{labelSetId}/runs` · W4
- [ ] `GET /v1/evals/label-sets/{labelSetId}/scores` · W4
- [ ] `GET /v1/evals/runs/{runId}` · W4
- [ ] `GET /v1/evals/runs/{runId}/cases` · W4

## Ghi (35)

- [ ] `POST /agents/my-chat/{name}` · P2
- [ ] `POST /chat-session-groups/` · P2
- [ ] `PATCH /chat-session-groups/sessions/{sessionId}/group` · P2
- [ ] `PUT /chat-session-groups/{publicId}` · P2
- [ ] `DELETE /chat-session-groups/{publicId}` · P2
- [ ] `POST /chat-session-groups/{publicId}/sessions` · P2
- [ ] `DELETE /chat-session-groups/{publicId}/sessions` · P2
- [ ] `POST /chat-sessions/` · P2
- [ ] `POST /chat-sessions/import` · P2
- [ ] `POST /chat-sessions/share/{shareId}` · P2
- [ ] `PUT /chat-sessions/{sessionId}` · P2
- [ ] `DELETE /chat-sessions/{sessionId}` · P2
- [ ] `PUT /chat-sessions/{sessionId}/agent-state` · P2
- [ ] `PUT /chat-sessions/{sessionId}/archive` · P2
- [ ] `POST /chat-sessions/{sessionId}/background-tasks` · P2
- [ ] `POST /chat-sessions/{sessionId}/background-tasks/{taskId}/cancel` · P2
- [ ] `POST /chat-sessions/{sessionId}/background-tasks/{taskId}/steer` · P2
- [ ] `POST /chat-sessions/{sessionId}/edit-message` · P2
- [ ] `POST /chat-sessions/{sessionId}/messages` · P2
- [ ] `POST /chat-sessions/{sessionId}/restore` · P2
- [ ] `PATCH /chat-sessions/{sessionId}/state` · P2
- [ ] `POST /chat-sessions/{sessionId}/subagents` · P2
- [ ] `POST /chat-sessions/{sessionId}/subagents/{childSessionId}/archive` · P2
- [ ] `POST /chat-sessions/{sessionId}/subagents/{childSessionId}/cancel` · P2
- [ ] `POST /chat-sessions/{sessionId}/subagents/{childSessionId}/run` · P2
- [ ] `POST /chat-sessions/{sessionId}/switch-branch` · P2
- [ ] `POST /studio-approvals/{approvalId}/decision` · P2
- [ ] `POST /v1/evals/label-sets` · P2
- [ ] `PATCH /v1/evals/label-sets/{labelSetId}` · P2
- [ ] `DELETE /v1/evals/label-sets/{labelSetId}` · P2
- [ ] `POST /v1/evals/label-sets/{labelSetId}/examples` · P2
- [ ] `PUT /v1/evals/label-sets/{labelSetId}/examples/{exampleId}` · P2
- [ ] `DELETE /v1/evals/label-sets/{labelSetId}/examples/{exampleId}` · P2
- [ ] `POST /v1/evals/label-sets/{labelSetId}/runs` · P2
- [ ] `POST /v1/evals/runs/{runId}/cancel` · P2
