# L3 · model-gateway: từng operation

[↑ L2: model-gateway](../L2-module/model-gateway.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (3)

- [ ] `GET /v1/llm/credentials/` · W3
- [ ] `GET /v1/llm/models` · W3
- [ ] `GET /v1/orgs/{orgId}/model-provider-keys` · W3

## Ghi (6)

- [ ] `POST /v1/llm/chat/completions` · P2
- [ ] `POST /v1/llm/credentials/` · P2
- [ ] `DELETE /v1/llm/credentials/{publicId}` · P2
- [ ] `PUT /v1/orgs/{orgId}/model-provider-keys/{provider}` · P2
- [ ] `DELETE /v1/orgs/{orgId}/model-provider-keys/{provider}` · P2
- [ ] `PATCH /v1/orgs/{orgId}/model-provider-keys/{provider}/mode` · P2
