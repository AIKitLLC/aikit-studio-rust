# L3 · fleet: từng operation

[↑ L2: fleet](../L2-module/fleet.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (5)

- [ ] `GET /api/fleet/organizations/{organizationId}/computers` · W3
- [ ] `GET /api/fleet/organizations/{organizationId}/tasks` · W3
- [ ] `GET /api/fleet/organizations/{organizationId}/tasks/{taskId}` · W3
- [ ] `GET /api/fleet/organizations/{organizationId}/tasks/{taskId}/artifacts/{artifactId}` · W3
- [ ] `GET /api/fleet/organizations/{organizationId}/tasks/{taskId}/messages` · W3

## Ghi (8)

- [ ] `POST /api/fleet/organizations/{organizationId}/agents` · P2
- [ ] `POST /api/fleet/organizations/{organizationId}/agents/{computerId}/pull` · P2
- [ ] `DELETE /api/fleet/organizations/{organizationId}/computers/{computerId}` · P2
- [ ] `POST /api/fleet/organizations/{organizationId}/enrollments` · P2
- [ ] `POST /api/fleet/organizations/{organizationId}/tasks` · P2
- [ ] `POST /api/fleet/organizations/{organizationId}/tasks/{taskId}/cancel` · P2
- [ ] `POST /api/fleet/organizations/{organizationId}/tasks/{taskId}/messages` · P2
- [ ] `POST /api/fleet/organizations/{organizationId}/tasks/{taskId}/report` · P2
