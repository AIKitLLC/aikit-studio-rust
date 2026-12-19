# ADR-003: Lựa chọn khi viết code P1 (framework, CLI, phạm vi đọc, cache)

Trạng thái: em chọn theo luật "chủ động drive", 2026-12-19. Mọi mục đều đảo ngược được, chưa có gì lên prod.

## WHY
P1 cần bằng chứng đo được rằng module Rust trả lời giống Worker cũ (parity) với chi phí thấp. Sau v1.1 (2/12) có 3 việc đổi nền: Laravel Rust lên 0.4.0, backend cũ đổi luật đọc member, và máy làm việc không tải được CLI. Mỗi mục dưới đây ghi lý do, điểm và phương án bị loại.

## 1. Phiên bản Laravel Rust
Sự thật (crates.io, đọc 2026-12-19 11:40 UTC): 0.1.4 (1/12) → 0.2.0 (4/12) → 0.3.0 (8/12) → 0.4.0 (16/12). docs/upgrade.md của 0.4.0 ghi 7 thay đổi API phá vỡ trong 12 ngày (1 + 2 + 4). Luật dừng của kế hoạch là "quá 3 thay đổi phá vỡ trong 2 tuần": **luật này đã chạm**.

Tiêu chí (trọng số): có bằng chứng sớm 30, chi phí sửa khi framework đổi 25, bản mới nhất có sửa bảo mật 20, đảo ngược được 15, khớp GO của anh 10.

| Phương án | Điểm |
|---|---|
| A. Dùng 0.4.0, pin đúng `=0.4.0`, framework chỉ nằm ở apps/studio-api | **8,45** |
| D. Viết domain không framework trước, HTTP đợi bản ổn định | 7,65 |
| C. Dừng chờ 1.0 (dự kiến giữa đến cuối tháng 1/2027, suy luận) | 6,10 |
| B. Giữ 0.1.x như kế hoạch | 5,55 |

Chọn A. WHY: bắt đầu từ 0.4.0 thì 7 thay đổi cũ tốn 0 công; thay đổi sau này chỉ chạm thư mục http/ và platform/ (crate organization không phụ thuộc framework). Loại B: phải đi qua 3 lần nâng cấp, thiếu các bản sửa rò bộ nhớ của 0.4.0. Loại C: 4 đến 6 tuần không có số đo. Loại D: không đo được RAM và độ trễ HTTP.

## 2. Laravel CLI
`laravel.com/install.sh` bị mạng của máy làm việc chặn (403), CLI không có trên crates.io. Dùng cargo thay: `cargo run -p studio-api -- migrate`, `cargo run -p studio-api` (serve). Không cần mở thêm host. Không chấm điểm vì không có lựa chọn khác.

## 3. GET organization vẫn ở bản cũ
Sự thật: handler cũ get-organization-by-id còn ghi "org gần đây" của người gọi (trackRecentOrganization trong waitUntil).
Tiêu chí: giữ nguyên hành vi 40, một nơi ghi (ADR-001) 25, công sức 20, giá trị bằng chứng 15.

| Phương án | Điểm |
|---|---|
| (a) Giữ ở Worker cũ, P1 chỉ chuyển 2 thao tác đọc member | **9,20** |
| (b) Bản mới phục vụ, gọi ngược Worker cũ để ghi | 6,70 |
| (c) Bản mới phục vụ, bỏ phần ghi | 6,10 |

Chọn (a): 2 route member đủ để đo RAM, độ trễ và parity. Loại (c) vì làm hỏng danh sách org gần đây.

## 4. Bản chép thêm bảng User
Danh sách member trả `user {id, email, userName}`.
Tiêu chí: giữ wire 40, một nơi ghi 20, độ trễ 20, lộ dữ liệu cá nhân 20.

| Phương án | Điểm |
|---|---|
| (i) Chép 3 cột của User sang Postgres | **9,00** |
| (ii) Gọi Worker cũ lấy thông tin user mỗi request | 8,40 |
| (iii) Bỏ trường user | 6,00 |

Chọn (i). Hệ quả: email người dùng nằm thêm ở Postgres Laravel Cloud, cần security review trước prod.

## 5. Cache tầng app: hoãn đến khi đo trên Laravel Cloud
Đo trên máy (Postgres cùng máy): p95 1,73 ms ở 50 RPS. Cache cộng thêm độ cũ vào ngân sách 60 giây và thêm việc xoá cache.
Tiêu chí: độ cũ 40, công sức 25, có bằng chứng 20, đạt chỉ tiêu cache hit 15.

| Phương án | Điểm |
|---|---|
| Hoãn, đo độ trễ thật trên Laravel Cloud trước | **8,55** |
| Làm ngay (xoá theo orgId mỗi lô chép, v1.1) | 6,35 |

Chỉ tiêu "cache hit ≥ 70%" đặt trước khi có số đo; nếu p95 trên Laravel Cloud vẫn dưới 80 ms thì chỉ tiêu này nên bỏ (suy luận, chờ số đo).
