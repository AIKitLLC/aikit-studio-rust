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

## Chi phí cần đo trước prod
Câu truy vấn watermark quét cả bảng (OrganizationMember không có index updatedAt, và julianday() không dùng index). Mỗi lần pull đọc khoảng tổng số org + member. Kéo 15 giây một lần là 5.760 lần mỗi ngày. Cần số dòng thật trên prod (anh đã có lệnh đếm chỉ đọc) và giá rows read hiện tại của D1 (chưa xác minh) trước khi bật.

## Đã kiểm trên máy (2026-12-19)
- Lần pull đầu: 62 org, 113 member, 113 user trong 113 ms.
- 372/372 câu trả lời của Worker cũ và module mới giống hệt (cùng token, 62 org, list, get, lọc role, người ngoài).
- Xoá member qua API cũ: module mới thôi trả member đó sau 4,1 giây (chu kỳ pull 5 giây khi thử).
- Xoá cứng một member: pull không thấy, reconcile đánh dấu mất, hai bên lại giống nhau.
- Đổi userName trên D1: reconcile làm mới, hai bên giống nhau.
- Dừng bộ chép quá 60 giây: module mới trả 503 READ_MODEL_STALE.

## Bước tiếp trước khi bật bộ chép trên prod
WHY: mỗi lần kéo quét cả bảng, nên chi phí rows read của D1 tỉ lệ với số dòng thật × 5.760 lần mỗi ngày.
1. Đếm số dòng trên D1 prod (chỉ đọc, anh chạy, vì lần em chạy truy vấn prod trước đây bị nền tảng chặn):
   `npx wrangler d1 execute aikit_studio_prod --env aikit --remote --command "SELECT (SELECT COUNT(*) FROM Organization) AS orgs, (SELECT COUNT(*) FROM OrganizationMember) AS members, (SELECT COUNT(*) FROM User) AS users"`
2. Đọc giá rows read hiện tại của D1 trên trang giá Cloudflare, tính chi phí tháng; nếu cao, chọn giữa chu kỳ kéo dài hơn (vẫn dưới trần 60 giây) và thêm index updatedAt ở repo cũ (P2).
3. Ops/CTO deploy Worker organization-read-sync (đặt SYNC_HMAC_KEY bằng secret, database_id prod trong [env.aikit]).
