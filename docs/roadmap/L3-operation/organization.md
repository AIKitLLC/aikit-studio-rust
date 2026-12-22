# L3 · organization: từng operation

[↑ L2: organization](../L2-module/organization.md) · [↑ L3: mục lục](README.md)

WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract test xanh trên cả hai bên.

## Đọc (30)

- [ ] `GET /api/v1/ba-role-permissions/activity/{activityId}` · W1
- [ ] `GET /api/v1/ba-role-permissions/activity/{activityId}/role/{role}` · W1
- [ ] `GET /api/v1/business-activities` · W1
- [ ] `GET /api/v1/business-activities/metadata` · W1
- [ ] `GET /api/v1/business-activities/{id}` · W1
- [ ] `GET /api/v1/join-requests/suggestions` · W1
- [x] `GET /api/v1/organizations` · W1 · đang ở: new · test: ct_ol01, ct_ol02, ct_ol03, ct_ol04, ct_ol05
- [x] `GET /api/v1/organizations/check-slug` · W1 · đang ở: new · test: ct_s01, ct_s02
- [x] `GET /api/v1/organizations/slug/{slug}` · W1 · đang ở: new · test: ct_s03, ct_s04
- [ ] `GET /api/v1/organizations/{id}` · W1 · đang ở: old · giữ ở bản cũ: handler cũ còn ghi dữ liệu (xem operations.json)
- [x] `GET /api/v1/organizations/{id}/ancestors` · W1 · đang ở: new · test: ct_h01, ct_h04, ct_h05, ct_h06
- [ ] `GET /api/v1/organizations/{id}/audit-logs` · W1
- [x] `GET /api/v1/organizations/{id}/children` · W1 · đang ở: new · test: ct_h02, ct_h03, ct_h04, ct_h05, ct_h06, ct_h07, ct_h08, ct_h09, ct_h10
- [x] `GET /api/v1/organizations/{id}/descendants` · W1 · đang ở: new · test: ct_h01, ct_h04, ct_h05, ct_h06, ct_h08
- [ ] `GET /api/v1/organizations/{id}/domains` · W1
- [x] `GET /api/v1/organizations/{id}/locale-defaults` · W1 · đang ở: new · test: ct_l01, ct_l02, ct_l03
- [x] `GET /api/v1/organizations/{id}/management-permissions` · W1 · đang ở: new · test: ct_p01, ct_p02
- [ ] `GET /api/v1/organizations/{id}/permissions-matrix` · W1
- [x] `GET /api/v1/organizations/{id}/tree` · W1 · đang ở: new · test: ct_h01, ct_h03, ct_h04, ct_h05, ct_h06, ct_h08, ct_h10
- [ ] `GET /api/v1/organizations/{orgId}/invitations` · W1
- [x] `GET /api/v1/organizations/{orgId}/members` · W1 · đang ở: new · test: ct_m01, ct_m02, ct_m03, ct_m04, ct_m05, ct_m06, ct_m07, ct_m09, ct_m10, ct_m11, ct_m12, ct_m13, ct_m14, ct_mv01, ct_mv02, ct_mv03, ct_mv04
- [x] `GET /api/v1/organizations/{orgId}/members/{memberId}` · W1 · đang ở: new · test: ct_m06, ct_m08, ct_mv02
- [ ] `GET /api/v1/organizations/{organizationId}/join-requests` · W1
- [ ] `GET /api/v1/users/me/invitations` · W1
- [ ] `GET /api/v1/users/me/memberships/{orgId}` · W1
- [ ] `GET /api/v1/users/me/pinned-organizations` · W1
- [ ] `GET /api/v1/users/me/plan` · W1
- [ ] `GET /api/v1/users/me/recent-organizations` · W1
- [ ] `GET /invitations/` · W1
- [ ] `GET /invitations/sent` · W1

## Ghi (39)

- [ ] `POST /api/v1/ba-role-permissions` · P2
- [ ] `POST /api/v1/ba-role-permissions/bulk` · P2
- [ ] `DELETE /api/v1/ba-role-permissions/{id}` · P2
- [ ] `POST /api/v1/business-activities` · P2
- [ ] `POST /api/v1/business-activities/seed` · P2
- [ ] `PATCH /api/v1/business-activities/{id}` · P2
- [ ] `DELETE /api/v1/business-activities/{id}` · P2
- [ ] `POST /api/v1/business-activities/{id}/permissions` · P2
- [ ] `DELETE /api/v1/business-activities/{id}/permissions` · P2
- [ ] `PATCH /api/v1/business-activities/{id}/toggle` · P2
- [ ] `POST /api/v1/join-requests/suggestions/dismiss` · P2
- [ ] `POST /api/v1/organizations` · P2
- [ ] `PATCH /api/v1/organizations/{id}` · P2
- [ ] `DELETE /api/v1/organizations/{id}` · P2
- [ ] `PATCH /api/v1/organizations/{id}/business-activities` · P2
- [ ] `POST /api/v1/organizations/{id}/domains` · P2
- [ ] `DELETE /api/v1/organizations/{id}/domains/{domainId}` · P2
- [ ] `PATCH /api/v1/organizations/{id}/locale-defaults` · P2
- [ ] `PATCH /api/v1/organizations/{id}/parent` · P2
- [ ] `POST /api/v1/organizations/{id}/restore` · P2
- [ ] `PATCH /api/v1/organizations/{id}/settings` · P2
- [ ] `PATCH /api/v1/organizations/{id}/toggle` · P2
- [ ] `POST /api/v1/organizations/{id}/transfer-ownership` · P2
- [ ] `POST /api/v1/organizations/{orgId}/invitations/{invitationId}/cancel` · P2
- [ ] `POST /api/v1/organizations/{orgId}/invitations/{invitationId}/resend` · P2
- [ ] `POST /api/v1/organizations/{orgId}/leave` · P2
- [ ] `POST /api/v1/organizations/{orgId}/members` · P2
- [ ] `DELETE /api/v1/organizations/{orgId}/members/{memberId}` · P2 · đang ở: old
- [ ] `PUT /api/v1/organizations/{orgId}/members/{memberId}/role` · P2 · đang ở: old
- [ ] `POST /api/v1/organizations/{organizationId}/join-requests` · P2
- [ ] `POST /api/v1/organizations/{organizationId}/join-requests/{requestId}/respond` · P2
- [ ] `POST /api/v1/users/me/invitations/{invitationId}/respond` · P2
- [ ] `POST /api/v1/users/me/pinned-organizations` · P2
- [ ] `PUT /api/v1/users/me/pinned-organizations/order` · P2
- [ ] `DELETE /api/v1/users/me/pinned-organizations/{organizationId}` · P2
- [ ] `DELETE /invitations/{id}/cancel` · P2
- [ ] `POST /invitations/{id}/resend` · P2
- [ ] `POST /invitations/{token}/accept` · P2
- [ ] `POST /invitations/{token}/decline` · P2
