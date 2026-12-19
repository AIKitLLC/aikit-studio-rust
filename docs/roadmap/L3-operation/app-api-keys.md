# L3 · app-api-keys: từng operation

[↑ L2: app-api-keys](../L2-module/app-api-keys.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (4)

- [ ] `GET /app-api/key` · W4
- [ ] `GET /app-api/orgs/{organizationId}/apps/{appId}/keys` · W4
- [ ] `GET /v1/app-api/orgs/{orgId}/apps/{appId}/data/{collection}` · W4
- [ ] `GET /v1/app-api/orgs/{orgId}/apps/{appId}/data/{collection}/{docId}` · W4

## Ghi (5)

- [ ] `POST /app-api/orgs/{organizationId}/apps/{appId}/keys` · P2
- [ ] `POST /app-api/orgs/{organizationId}/apps/{appId}/keys/{keyId}/revoke` · P2
- [ ] `POST /app-api/orgs/{organizationId}/apps/{appId}/keys/{keyId}/rotate` · P2
- [ ] `PUT /v1/app-api/orgs/{orgId}/apps/{appId}/data/{collection}/{docId}` · P2
- [ ] `DELETE /v1/app-api/orgs/{orgId}/apps/{appId}/data/{collection}/{docId}` · P2
