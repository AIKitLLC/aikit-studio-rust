# L1 · Hướng 1: chi phí và tốc độ Studio

[↑ L1: ba hướng](README.md) · [↑ L0](../L0-tong-quan/README.md) · [↓ L2: module](../L2-module/README.md) · [↓ L3: operation](../L3-operation/README.md)

## WHY
Lời anh 1/12: "optimize project tối da và cache hit". Hướng này chuyển từng operation của bản cũ sang Laravel for Rust theo kiểu strangler: bản cũ phục vụ mọi thứ cho tới khi bản mới chứng minh bằng contract test là trả lời giống hệt. Đọc đi trước vì D1 vẫn là nơi ghi duy nhất (ADR-001), nên đọc chuyển được mà không phải đụng đường ghi cũ.

## Số đo để chấm (05/01/2027)
- Operation chuyển được mỗi ngày làm (W0: 2, kèm toàn bộ hạ tầng).
- Contract test xanh trên cả hai bên, và diff câu trả lời trên dữ liệu thật.
- p95 và RAM trên máy (W0: 1,73 ms ở 50 req/s, 22,6 MB).
- Số vòng sửa lỗi compile mỗi lát (W0: 4).
- Cache hit: chưa có, cần tải thật hoặc bản ghi tải (ADR-003 #5).

## Checklist và timeline
### W0 · 19/12/2026 · xong
- [x] Domain organization không phụ thuộc framework (role, lineage, 404 theo ORG-HR-04)
- [x] 2 đọc member trên Postgres, wire giống bản cũ
- [x] 14 contract test xanh cả hai bên, 3 lần
- [x] Bộ chép D1 sang Postgres kèm reconcile, đo chi phí D1 prod (+$0)
- [x] Repo riêng tư, không workflow

### W1 · 22/12/2026 đến 02/01/2027 (ước tính) · [L2 organization](../L2-module/organization.md)
- [ ] Liệt kê bảng D1 mà 28 GET còn lại đọc (organization, invitation, join request, business activity, role permission, domain, audit log, pinned, recent, plan)
- [ ] Mở rộng bộ chép cho các bảng đó, reconcile, chạy lại ST
- [ ] Contract test cho từng GET, xanh trên bản cũ trước
- [ ] Port theo nhóm: cây org (ancestors, children, descendants, tree), slug, quyền, invitation, join request, business activity (đang làm: cây org, slug, locale-defaults, management-permissions, list xong 22/12, 9/28)
- [ ] GET org theo id: chờ chỗ ghi recent org (ADR-003 #3)
- [x] Sửa lỗi 400 của 2 route member sang kiểu zod v4 như Worker cũ trả hôm nay (thấy và sửa 22/12)
- [x] Nhóm kế (Rewrite Lead chấm 22/12, 10,0 điểm). Cổng bảng đọc từ code cũ 22/12: list, check-slug, slug, management-permissions, locale-defaults chỉ đọc Organization và OrganizationMember; permissions-matrix đọc bảng business activity nên sang nhóm đó (xong 22/12: check-slug, slug, locale-defaults, management-permissions, list; Rewrite Lead APPROVE cả 5, đã vào main)
- Nợ ghi lại, không làm ở P1: settings hỏng trả 400 ngay cả với người ngoài, nên lộ org có tồn tại. Bản cũ làm vậy và P1 giữ giống bản cũ; AZ-007 (404 thay mọi lộ) là đích của P2
- [ ] Diff cũ và mới trên dữ liệu thật, đo p95 và RAM (đang làm, 22/12: cây org 1992/2072 giống hệt, p95 tree 3,17 ms; list org 5894/6078, p95 list 8,3 ms; còn lại chỉ khác chữ lỗi V8)
- [ ] Chạy lại `tools/roadmap/gen.py`, cập nhật STATUS.md

### W2 · 04/01 đến 22/01/2027 (ước tính)
- [ ] Đọc của system-workflow, usage, work-item, agent-management, project (32 GET). Thứ tự theo điểm ở [L2](../L2-module/README.md)
- [ ] Đo cache hit đầu tiên khi có bản ghi tải

### Nâng cấp framework · 12/01 đến 26/01/2027 (Laravel hẹn, em tự tính)
- [ ] Đọc upgrade guide của 1.0, nâng `=0.4.0` lên, chạy lại toàn bộ test

### W3 · 25/01 đến 12/02/2027 (ước tính)
- [ ] Đọc của 7 module nhỏ (model-gateway sau cổng bảo mật)

### W4, W5 · chưa đặt ngày
- [ ] Cổng bảo mật cho module giữ khoá, tiền, đăng nhập (identity, billing, app-api-keys, model-gateway)
- [ ] Module lớn: ai-conversation-engine, public-apps, ops, connectors, admin

### P2 · ghi · cần anh GO lên cloud
- [ ] Cổng chuyển chủ dữ liệu từng module, thu quyền deny-first, 360 operation ghi
