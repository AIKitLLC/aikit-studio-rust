# ADR-001: Dữ liệu organization ở P1 khi module mới chạy trên Laravel Cloud

Trạng thái: đã chốt (Tony, 2026-12-02). Đây là quyết định thiết kế. Chưa phải đồng ý tạo tài khoản, chi tiền, tạo repo hay deploy.

## WHY
- Guard quyền ở các module cũ (coding-mode worker-access-guard, installation-access-guard, agent-management OrganizationMembershipGateway, project) đều đọc D1. Nếu D1 nhận bản chép trễ, member đã bị thu quyền vẫn qua guard trong khoảng trễ. Thu quyền sai là lỗ hổng bảo mật.
- Giữ D1 là nơi ghi duy nhất ở P1 thì thu quyền có hiệu lực ngay ở mọi guard cũ, không cần sửa handler ghi cũ.
- Lùi việc chuyển chủ sang P2 đổi "rủi ro chưa đo" lấy "rủi ro đã đo qua cổng".

## Quyết định
1. P1: D1 vẫn là nơi ghi duy nhất của Organization và OrganizationMember. Postgres trên Laravel Cloud là bản chép một chiều chỉ để đọc.
2. Lát cắt P1: 3 operation đọc (GET org, list member, get member) chạy thật trên module mới. PUT role và DELETE member chỉ có spec và test, bản cũ phục vụ. File operations.json ghi operation -> served_by: old | new | dark.
3. Chép D1 -> Postgres: kéo theo watermark qua Worker trung gian (HMAC-SHA256, cửa sổ 5 phút, chống lặp nonce), cộng reconcile toàn bảng mỗi đêm (bắt buộc).
4. P2: chuyển chủ sang Postgres sau cổng đo được. Thu quyền dùng deny-first.

## Điểm (trọng số trong ngoặc)
- Phạm vi làm chủ P1 (1 nguồn ghi 25, rủi ro thu quyền 30, công sức 25, chứng minh ghi 10, trễ 10): (a) D1 ghi, Postgres đọc 8,65 (chỉ xét P1); (b) chuyển chủ ngay P1 6,35; (c) chia theo cột 4,00. Xét cả lộ trình: chuyển ở P2 sau cổng 7,70 so với (b) 6,35.
- Cơ chế chép (trễ 30, thứ tự 25, lỗi/lặp 25, vận hành 20): M1 kéo watermark 8,55; M4 snapshot cron 7,90; M2 Cloudflare Queues 7,20; M3 ghi đồng bộ 4,40.
- Thu quyền ở P2 (cửa sổ 40, tái cấp nhầm 20, công sức 25, hồi phục 15): deny-first 6,95; Postgres trước rồi outbox 6,40. Nhạy trọng số: cửa sổ 30, công sức 35 thì outbox thắng 6,80 so với 6,55.

## Phương án bị loại và lý do
- (b) Chuyển chủ ngay P1: phải sửa 4 handler ghi cũ (tạo org, mời, rời org, chuyển root owner) gọi sang Laravel Cloud trong cùng request; không fail closed được sau khi D1 đã commit.
- (c) Chia theo cột: cột role bị ghi từ hai phía, BR-004 và BR-024 không kiểm được.
- M2 Queues: Queues có pull consumer và publish qua HTTP từ ngoài Workers, nhưng D1 không có outbox hay CDC, nên vẫn phải sửa mọi handler ghi cũ để phát sự kiện.
- M3 ghi đồng bộ: sau khi D1 commit không còn cách từ chối.
- M4 snapshot: trễ bằng chu kỳ cron.

## Chi tiết chép
- Bảng thật: Organization, OrganizationMember (model Prisma, không @@map). Chép Organization trước OrganizationMember (khoá ngoại).
- updatedAt do Prisma client đặt. PrismaOrganizationRepository.moveSubtree ghi updatedAt = CURRENT_TIMESTAMP bằng SQL thô, định dạng có thể khác (chưa kiểm trên prod). updatedAt là giờ app lúc dựng câu lệnh, không phải lúc commit.
- Vì vậy: chuẩn hoá updatedAt về epoch ms trước khi so; quét lùi max(5 phút, 2 lần thời gian lô trước); ghi Postgres bằng INSERT ... ON CONFLICT DO UPDATE.
- Xoá: không use case organization nào gọi xoá cứng member, nhưng xoá Organization cascade sang bảng con. Reconcile đêm so hai chiều; hàng mất ở D1 thì xoá mềm ở Postgres. Giữ cột deletedAt; module mới trả 404 cho member đã xoá mềm.
- MAX_COPY_LAG = 60 giây (kéo mỗi 15 giây). Đo bằng now() - last_successful_pull_completed_at. Vượt trần thì GET member trả 503, không trả dữ liệu cũ.

## Cổng chuyển chủ P2
- ST-01..ST-06 xanh 7 ngày liên tục trên shadow.
- p99 độ trễ chép dưới 30 giây trong 7 ngày đó.
- Allow-list ghi của Worker đã test: HMAC sai, timestamp cũ, nonce lặp.
- Một lần reconcile đêm ra diff = 0.
- ORG_AUTHZ_MODE vẫn off, có test canh.

## Thu quyền ở P2 (deny-first)
- Postgres tx1 ghi revoke_intent; gọi Worker revokeMember trên D1 đồng bộ; Postgres tx2 áp revoke và đóng intent. Worker lỗi thì 503, chưa ai mất quyền. Chết giữa chừng thì job hoàn tất intent còn mở.
- Bộ chép Postgres -> D1 không ghi đè revoke (tombstone thắng) và bỏ qua member có intent đang mở. Mời lại phải mang version mới.
- Cấp quyền ngược lại: Postgres trước, D1 sau.

## Test của phần chép
- ST-01 xoá member qua bản cũ, trong MAX_COPY_LAG module mới không trả member đó hoặc trả 503 (target).
- ST-02, ST-03 guard cũ từ chối ngay sau hạ role hoặc xoá (parity).
- ST-04 thứ tự khoá ngoại; ST-05 chạy lại từ cursor không nhân đôi, không mất hàng; ST-06 trễ quá trần thì 503 (target).
- ST-07 reconcile bắt hàng mất do cascade; ST-08 commit trễ trong cửa sổ quét lùi không mất hàng.
- ST-09 revoke rồi mời lại với version mới thành công; ST-10 intent đang mở thì bộ chép không ghi đè (P2).

## Chưa kiểm
- Laravel Cloud Postgres: phiên bản, vùng, giá, secret, IP ra ngoài. Web search trong Studio chưa bật.
- Định dạng updatedAt thật trên D1 prod.

## Phụ lục A (2026-12-19, khi bắt đầu viết code)
- Đọc lại lumilink-be 7732475. Ba điểm đổi phạm vi chép, chi tiết và điểm ở ADR-003:
  1. GET org vẫn do Worker cũ phục vụ, vì handler cũ còn ghi "org gần đây" của người gọi.
  2. Bản chép thêm User(id, email, userName), vì danh sách member trả các trường này.
  3. Kiểm quyền theo vai trò hiệu lực: vai trò trực tiếp, hoặc OWNER/ADMIN kế thừa từ org cha đang Active. Bản chép cần thêm parentId, path, status, isDeleted, kind của Organization.
- Cổng P2 ghi "ORG_AUTHZ_MODE vẫn off": HARD-RULES.md của module cũ nay viết "Production runs with ORG_AUTHZ_MODE=enforce", nhưng wrangler.toml [env.aikit.vars] không đặt biến này nên code đọc ra off. Có thể đặt bằng secret (chưa xác minh). Cần chốt lại trước khi dùng điều kiện cổng này.
