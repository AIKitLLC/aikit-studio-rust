# L2 · schedule-management

[↑ L2: mục lục](README.md) · [↓ L3: từng operation](../L3-operation/schedule-management.md) · [↑ L1: hướng chi phí và tốc độ](../L1-huong/1-chi-phi-toc-do.md)

WHY: module này có 9 operation (4 đọc, 5 ghi) trong bản cũ. Điểm thứ tự 60/100 (D 2, P 3, R 2, S 5, K 4), nên nằm ở W3: Đọc của 7 module nhỏ, 25/01 đến 12/02/2027 (ước tính).

## Checklist đọc (P1, D1 vẫn là nơi ghi)

- [ ] Chép spec cũ vào docs/contracts/ kèm SHA nguồn
- [ ] Liệt kê bảng D1 mà các GET đọc, thêm vào bộ chép và reconcile
- [ ] Viết contract test cho từng GET, xanh trên bản cũ
- [ ] Port use case đọc vào modules/, không phụ thuộc framework
- [ ] Nối HTTP ở apps/studio-api, xanh trên bản mới 3 lần
- [ ] So câu trả lời cũ và mới trên dữ liệu thật (diff_old_new)
- [ ] Đo p95 và RAM, ghi vào docs/p1-measurements.md
- [ ] Mọi GET có served_by new trong operations.json

## Checklist ghi (P2, cần anh GO lên cloud)

- [ ] Cổng chuyển chủ dữ liệu sang Postgres, đo được (kiểu ADR-001)
- [ ] Thu quyền deny-first, test ST cho đường ghi
- [ ] Port use case ghi, test parity (0/5)
- [ ] Chuyển route có đường lùi, theo dõi lỗi và độ trễ

## Luật

- [ ] Đối chiếu HARD-RULES.md của module cũ (nếu có)
- [ ] Bảo mật review trước khi merge
