# L2 · organization

[↑ L2: mục lục](README.md) · [↓ L3: từng operation](../L3-operation/organization.md) · [↑ L1: hướng chi phí và tốc độ](../L1-huong/1-chi-phi-toc-do.md)

WHY: module này có 69 operation (30 đọc, 39 ghi) trong bản cũ. Điểm thứ tự 77/100 (D 5, P 4, R 3, S 2, K 4), nên nằm ở W1: Organization: phần đọc còn lại, 22/12/2026 đến 02/01/2027 (ước tính).

Ghi chú: W0 xong 2 đọc member ngày 19/12. W1 là phần đọc còn lại.

## Checklist đọc (P1, D1 vẫn là nơi ghi)

- [x] Chép spec cũ vào docs/contracts/ kèm SHA nguồn
- [ ] Liệt kê bảng D1 mà các GET đọc, thêm vào bộ chép và reconcile (đang làm: 11/30)
- [ ] Viết contract test cho từng GET, xanh trên bản cũ (đang làm: 11/30)
- [ ] Port use case đọc vào modules/, không phụ thuộc framework (đang làm: 11/30)
- [ ] Nối HTTP ở apps/studio-api, xanh trên bản mới 3 lần (đang làm: 11/30)
- [ ] So câu trả lời cũ và mới trên dữ liệu thật (diff_old_new) (đang làm: 11/30)
- [ ] Đo p95 và RAM, ghi vào docs/p1-measurements.md (đang làm: 11/30)
- [ ] Mọi GET có served_by new trong operations.json

## Checklist ghi (P2, cần anh GO lên cloud)

- [ ] Cổng chuyển chủ dữ liệu sang Postgres, đo được (kiểu ADR-001)
- [ ] Thu quyền deny-first, test ST cho đường ghi
- [ ] Port use case ghi, test parity (0/39)
- [ ] Chuyển route có đường lùi, theo dõi lỗi và độ trễ

## Luật

- [ ] Đối chiếu HARD-RULES.md của module cũ (nếu có)
- [ ] Bảo mật review trước khi merge
