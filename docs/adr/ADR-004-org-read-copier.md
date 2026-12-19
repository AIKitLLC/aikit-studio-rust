# ADR-004: Bộ chép D1 sang Postgres cho P1 (chi tiết thực thi ADR-001 M1)

Trạng thái: em chọn theo luật "chủ động drive", 2026-12-19. Chạy và kiểm trên máy; chưa deploy.

## WHY
Module mới đọc Postgres, Worker cũ ghi D1 (ADR-001). Nếu bản chép trễ hoặc sai, người đã bị xoá khỏi org vẫn đọc được danh sách member. Bộ chép phải: chỉ đọc D1, có giới hạn độ trễ đo được, bắt được cả xoá cứng, và không bao giờ xoá nhầm hàng loạt.

## Sự thật đo được (local D1, lumilink-be 7732475)
- Prisma ghi DateTime trên D1 dạng text `2026-12-19T13:04:56.843+00:00`; SQL thô (`CURRENT_TIMESTAMP`) ghi `2026-12-19 13:01:54`. So text giữa hai dạng cho kết quả sai, nên so theo epoch ms (julianday) và gửi ISO có Z (strftime).
- Bảng User không có cột updatedAt: đổi email hay userName không để lại dấu thời gian.

## 1. Worker đọc riêng trong repo mới, không thêm route vào Worker cũ
Tiêu chí: không đụng repo cũ 30, bề mặt bảo mật 25, dễ deploy 20, dùng lại hạ tầng 15, chi phí 10.

| Phương án | Điểm |
|---|---|
| A. Worker `organization-read-sync` riêng, cùng D1, chỉ SELECT cố định | **7,90** |
| B. Thêm route vào Worker cũ | 6,35 |

Loại B: thêm PR vào repo prod cho một thử nghiệm P3, phải qua route-auth và kiểm kiến trúc của repo cũ.

## 2. Ký request: HMAC-SHA256, cửa sổ 5 phút, chưa có nonce
Tiêu chí: bảo mật 35, công sức 25, vận hành 20, độ trễ 20.

| Phương án | Điểm |
|---|---|
| (a) HMAC + cửa sổ 5 phút | **8,30** |
| (c) Cloudflare Access service token | 7,25 |
| (b) HMAC + nonce lưu trong Durable Object | 6,75 |

Chọn (a) vì Worker chỉ đọc: phát lại một request đã ký trong 5 phút chỉ lấy lại đúng dữ liệu kẻ đó đã có trong response gốc (TLS). Khác ADR-001 (có nonce): nonce bắt buộc khi P2 mở đường ghi.

## 3. User: chép theo member, làm mới khi reconcile
Tiêu chí: rủi ro dữ liệu cũ (không ảnh hưởng quyền) 25, sửa repo cũ 30, công sức và độ trễ 25, đúng quyền 20.

| Phương án | Điểm |
|---|---|
| Chép user khi member của họ đổi; reconcile làm mới mọi user đã chép | **8,20** |
| Đọc user qua Worker mỗi request | 7,95 |
| Thêm cột updatedAt cho User (migration D1 prod) | 6,65 |

Hệ quả: đổi tên hay email có thể trễ tới lần reconcile kế tiếp. Không ảnh hưởng quyền.

## 4. Mốc độ trễ là lúc pull bắt đầu
Bản chép chỉ mới bằng lúc nó bắt đầu đọc, nên ghi thời điểm bắt đầu làm `done_ms`. Chặt hơn ADR-001 (lúc xong), an toàn hơn.

## 5. Reconcile có chốt an toàn
Đọc id của Postgres trước, rồi id của D1 (hàng chép sau ảnh chụp không thể bị đánh dấu nhầm; id không tái dùng). Dừng, không đánh dấu gì, nếu D1 trả 0 id trong khi Postgres có, hoặc quá 20% bảng sẽ bị đánh dấu mất (D1 đang restore trông như trống).

## Chi phí trên prod (đo 2026-12-19, khoảng 8:55 sáng CST)
WHY: mỗi lần kéo quét cả bảng (OrganizationMember không có index updatedAt, và julianday() không dùng index), nên chi phí rows read tỉ lệ với số dòng thật × số lần kéo.

Số đo, chỉ đọc qua connector Cloudflare, `changes: 0`, D1 aikit_studio_prod:
- 111 org, 115 member, 11 user (tất cả org và member đều chưa xoá mềm).
- Thay đổi: 2 org và 2 member trong 24 giờ, 10 và 10 trong 7 ngày. Lần sửa mới nhất 2026-12-18 16:39 UTC.
- Câu watermark của member khi không có gì mới: `rows_read` 116. Một lần kéo cả hai bảng khoảng 228 dòng.

Tính chi phí (giá đọc ngày 2026-12-19 tại https://developers.cloudflare.com/d1/platform/pricing/ và https://developers.cloudflare.com/workers/platform/pricing/):
- Kéo 15 giây một lần: 5.760 lần mỗi ngày × 228 ≈ 1,3 triệu dòng mỗi ngày, khoảng 39 triệu mỗi tháng.
- Workers Paid gồm sẵn 25 tỉ rows read mỗi tháng, quá mức là $0,001 cho mỗi triệu. Bộ chép dùng khoảng 0,16% phần gồm sẵn, nên thêm $0.
- Request: 2 lần gọi mỗi lần kéo, khoảng 346 nghìn mỗi tháng, trong 10 triệu request gồm sẵn.
- Tài khoản đang ở Workers Paid là suy luận: D1 prod nặng 851 MB, quá giới hạn 500 MB của gói Free. Chưa xem trang billing.

Ngưỡng phải xem lại: khi org + member vượt khoảng 100 nghìn dòng, một tháng kéo 15 giây chạm khoảng 17 tỉ dòng, gần phần gồm sẵn. Lúc đó thêm index biểu thức cho updatedAt ở repo cũ (P2) hoặc kéo thưa hơn, vẫn dưới trần 60 giây.

## Đã kiểm trên máy (2026-12-19)
- Lần pull đầu: 62 org, 113 member, 113 user trong 113 ms.
- 372/372 câu trả lời của Worker cũ và module mới giống hệt (cùng token, 62 org, list, get, lọc role, người ngoài).
- Xoá member qua API cũ: module mới thôi trả member đó sau 4,1 giây (chu kỳ pull 5 giây khi thử).
- Xoá cứng một member: pull không thấy, reconcile đánh dấu mất, hai bên lại giống nhau.
- Đổi userName trên D1: reconcile làm mới, hai bên giống nhau.
- Dừng bộ chép quá 60 giây: module mới trả 503 READ_MODEL_STALE.

## Quyết định 2026-12-19, 9:00 sáng CST: chưa lên cloud
Lời anh Tony: "Ko cần tài khoản cloud. ở private trước".
- Code P1 nằm ở repo riêng tư AIKitLLC/aikit-studio-rust. Không mở tài khoản Laravel Cloud, không deploy Worker organization-read-sync.
- WHY không deploy Worker một mình: không có Postgres nào kéo từ nó, nên deploy chỉ thêm một cửa vào D1 prod mà không dùng.
- Chi phí D1 đã đo (mục Chi phí trên prod), nên khi anh muốn lên cloud thì chỉ còn hai bước: Ops/CTO deploy Worker (SYNC_HMAC_KEY bằng secret, database_id prod trong [env.aikit]) và tạo Postgres ở nơi anh chọn.

Ước tính Laravel Cloud để tham khảo khi đó (giá từ bản lưu ngày 2026-10-28 của https://laravel.com/cloud/docs/pricing.md, chưa đọc được trang hôm nay vì laravel.com chặn trình duyệt của em):
- Kéo 15 giây một lần nghĩa là Postgres không bao giờ ngủ (mỗi truy vấn đặt lại thời gian chờ scale-to-zero), nên tính đủ 672 giờ mỗi tháng.
- Serverless Postgres 0,25 CU: 672 × $0,106 × 0,25 ≈ $17,81. App Flex 512MB luôn chạy: 672 × $0,00893 ≈ $6,00. Lưu trữ 0,5 GB ≈ $0,25.
- Gói Starter $5 kèm $5 tín dụng. Tổng khoảng $24 mỗi tháng.

## Cập nhật 2026-12-19 (sau ADR-005)
Tony sau đó yêu cầu đưa repo thành public và thử dùng Rattle thay Rust. Quyết định public thay thế
ý "ở private trước" ở trên; phần triển khai/cloud vẫn chưa đổi. Xem `ADR-005-rattle.md`.
