# L3 · coding-mode: từng operation

[↑ L2: coding-mode](../L2-module/coding-mode.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (7)

- [ ] `GET /api/coding-mode/github/installations` · W4
- [ ] `GET /api/coding-mode/github/installations/install-url` · W4
- [ ] `GET /api/coding-mode/runners/` · W4
- [ ] `GET /api/coding-mode/runners/{runnerId}/jobs` · W4
- [ ] `GET /api/coding-mode/sessions/{sessionId}/config` · W4
- [ ] `GET /api/coding-mode/tasks/` · W4
- [ ] `GET /api/coding-mode/tasks/{taskId}` · W4

## Ghi (14)

- [ ] `POST /api/coding-mode/github/installations/verify` · P2
- [ ] `POST /api/coding-mode/github/installations/{installationId}/organization` · P2
- [ ] `POST /api/coding-mode/llm/v1/chat/completions` · P2
- [ ] `POST /api/coding-mode/runners/` · P2
- [ ] `POST /api/coding-mode/runners/heartbeat` · P2
- [ ] `POST /api/coding-mode/runners/jobs/claim` · P2
- [ ] `POST /api/coding-mode/runners/jobs/{jobId}/cancel` · P2
- [ ] `POST /api/coding-mode/runners/jobs/{jobId}/report` · P2
- [ ] `DELETE /api/coding-mode/runners/{runnerId}` · P2
- [ ] `POST /api/coding-mode/runners/{runnerId}/jobs` · P2
- [ ] `POST /api/coding-mode/sessions/{sessionId}/disable` · P2
- [ ] `POST /api/coding-mode/sessions/{sessionId}/enable` · P2
- [ ] `POST /api/coding-mode/tasks/` · P2
- [ ] `POST /api/coding-mode/tasks/{taskId}/cancel` · P2
