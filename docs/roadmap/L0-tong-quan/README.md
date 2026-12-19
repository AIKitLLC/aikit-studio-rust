# L0 · Tổng quan

[↑ Mục lục lộ trình](../README.md) · [↓ L1: ba hướng](../L1-huong/README.md) · [Bảng trạng thái](../../STATUS.md)

## WHY
Lời anh ngày 1/12/2026: "viết lại toàn bộ AI Kit Studio bằng Laravel rust nhé, optimize project tối da và cache hit". Ngày 19/12 anh chọn "Multi options cho AI Kit Studio": chạy nhiều hướng cùng lúc, chọn theo số đo, vẫn mở để đổi. Cùng ngày anh dặn "ở private trước": không tài khoản cloud, không deploy.

## Đích và hiện tại (19/12/2026)
- Bản cũ có 597 operation (237 đọc, 360 ghi) trong 22 nhóm module, đếm từ openapi của lumilink-be `7732475`. Bản mới chạy 2, khoảng 0,3%.
- Giống bản cũ: 14/14 contract test xanh cả hai bên, 372/372 câu trả lời giống hệt.
- Trên máy: p95 1,73 ms ở 50 req/s, RAM 22,6 MB lúc rảnh. Chưa có số trên cloud.

## Ba hướng chạy song song
| Hướng | Mục tiêu | Số đo để chấm | Chi tiết |
|---|---|---|---|
| 1. Chi phí và tốc độ Studio | Chuyển dần 597 operation, đo cache hit | Operation mỗi ngày làm, test xanh 2 bên, p95, RAM, vòng sửa compile | [L1](../L1-huong/1-chi-phi-toc-do.md) |
| 2. Port Audit | Bán audit "chuyển Laravel PHP sang Rust" qua phễu Audit A | Giờ quét một app PHP, % mục ánh xạ được, tốc độ trước và sau, lead | [L1](../L1-huong/2-port-audit.md) |
| 3. OSS | Đóng góp lên Laravel for Rust từ lỗi thật | Maintainer trả lời trong 7 ngày, issue được nhận, PR được merge | [L1](../L1-huong/3-oss.md) |

## Timeline
Ngày có chữ "ước tính" là em tự đặt từ nhịp W0 (2 operation cùng toàn bộ hạ tầng trong 1 ngày làm ngày 19/12). Sau W1 em đặt lại theo nhịp đo được.

| Thời gian | Việc | Hướng | Trạng thái |
|---|---|---|---|
| 19/12/2026 | W0: 2 đọc member, bộ chép D1 sang Postgres, repo riêng tư | 1 | Xong |
| 19/12/2026 | Bản mẫu Port Audit v0, nháp issue OSS | 2, 3 | Xong (nháp) |
| 22/12 đến 24/12 | Quét một app Laravel PHP công khai, port một endpoint đọc, đo trước và sau trên máy | 2 | Chưa làm (ước tính) |
| 22/12 đến 02/01/2027 | W1: 28 đọc còn lại của organization | 1 | Chưa làm (ước tính) |
| Khi anh nói "đăng" | Đăng issue rustls lên laravel/rust-framework | 3 | Chờ anh |
| 05/01/2027 | Mốc chọn hướng: chấm ba hướng bằng số đo, xem tiêu chí dưới | Cả ba | Chưa tới |
| 04/01 đến 22/01/2027 | W2: đọc của 5 module điểm cao | 1 | Chưa làm (ước tính) |
| 12/01 đến 26/01/2027 | Laravel for Rust 1.0 (Laravel hẹn 6 đến 8 tuần sau 1/12, em tự tính), nâng cấp 1 đến 2 ngày | 1 | Chờ Laravel |
| 25/01 đến 12/02/2027 | W3: đọc của 7 module nhỏ | 1 | Chưa làm (ước tính) |
| Chưa đặt ngày | W4 (module cần cổng bảo mật), W5 (module lớn, connector) | 1 | Chưa làm |
| Chưa đặt ngày | P2: chuyển ghi sang Postgres, 360 operation | 1 | Cần anh GO lên cloud |

## Tiêu chí chấm ngày 05/01/2027
Doanh thu sớm 30, giảm chi phí và tăng tốc Studio 25, bằng chứng đo được 20, công sức 15, ảnh hưởng OSS 10. Điểm mỗi hướng lấy từ số đo ở L1, không lấy từ cảm giác.

## Checklist cấp L0
- [x] Bảng trạng thái và target ([STATUS.md](../../STATUS.md))
- [x] Checklist và timeline nhiều cấp (thư mục này)
- [x] Mỗi hướng có bước đầu: W0 xong, Port Audit v0 nháp, issue OSS nháp
- [ ] Mỗi hướng có số đo đầu tiên trước 05/01/2027
- [ ] Chọn hướng ngày 05/01/2027 và ghi WHY
- [ ] Anh GO lên cloud (khi cần P2 hoặc đo thật)
