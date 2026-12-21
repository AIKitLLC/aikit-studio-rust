# ADR-006: Product hóa Rattle organization API (P1, MCP-first)

Trạng thái: chấp nhận ngày 2026-12-20 theo yêu cầu của Tony: "Làm product luôn đi nhé, dùng MCP
đầy đủ đi". ADR-005 trước đó ghi phạm vi research-only (lựa chọn 2); yêu cầu mới mở lại phạm vi
product.

## WHY
Bản Rattle hiện đã port domain, use case, sync flow, ép kiểu input, parser query và JSON wire
nhưng chỉ có harness trong bộ nhớ. Để thành product, cần một binary chạy thật: nhận HTTP, xác thực
session, trả JSON đúng contract P1, đọc dữ liệu từ nguồn bền và có kiểm chứng end-to-end. Đồng thời
dùng AI Kit Studio MCP làm nơi theo dõi và tích hợp thay vì thao tác rời rạc.

## Quyết định
- Xây binary Rattle Rust-dialect trong `rattle/organization-core` trước, giữ repo public.
- HTTP/1.1 server dùng `std::net::TcpListener` + thread cho mỗi kết nối; bind mặc định
  `127.0.0.1:8000`, cấu hình qua `LISTEN_ADDR`.
- Route P1: `GET /up`, `GET /api/v1/organizations/{orgId}/members`,
  `GET /api/v1/organizations/{orgId}/members/{memberId}`. Các route khác trả 404 JSON.
- Auth: chấp nhận **HS256** (chưa hỗ trợ HS384/HS512), Bearer trước rồi cookie
  `studio_session`/`__Host-studio_session`; kiểm tra `exp`/`nbf`, từ chối `aud`; ba lỗi 401 theo
  `wire.rs`/`error.rs` của Rust. Đây là khác biệt có chủ đích so với Rust cho tới khi làm đủ HS*.
- Wire: JSON serializer thủ công khớp `apps/studio-api/src/http/wire.rs`; thứ tự field và các
  field camelCase giữ như Rust (`isActive`, `deletedAt`, `totalPages`, `userName`).
- Nguồn dữ liệu phase 1: snapshot TSV cấu hình qua `RATTLE_SNAPSHOT` (org và member/user rows),
  nạp vào `MemoryStore` của Rattle. Đây chưa phải Postgres/D1; phase sau mới thay adapter này.
- Freshness: dùng `is_fresh` với thời điểm nạp snapshot và `ORG_READ_MAX_LAG_SECONDS`; tài liệu ghi
  rõ snapshot tĩnh sẽ thành stale quá ngưỡng nếu không được làm mới.
- MCP: repo đã liên kết với project 20 (`AIKit Studio · Viết lại bằng Laravel Rust`); work item
  API `34acfef7-5d9b-445c-87d9-53845b3d795e` (autoStart false) và bản sync từ GitHub issue #1
  `4d71b82e-aa91-46b2-a281-1b69d55ba491` đang stopped; issue công khai
  <https://github.com/AIKitLLC/aikit-studio-rust/issues/1>.
- Chưa có Cloudflare binding nào cho project 20 (MCP `get_projects_publicid_cloudflare` trả rỗng);
  không thể deploy qua MCP lúc này. Ghi blocker thay vì giả vờ deploy.

## Kết quả hiện thực (2026-12-20, đã kiểm trong VM x86-64 Linux)
- Server: `server.rt` dùng `TcpListener` + thread/connection, đọc tối đa 8 KiB request head,
  gọi `service::handle_request`, trả HTTP/1.1 với Content-Length và Connection: close.
- Handler: `http_message.rt` parse request/header/route, `service.rt` thực hiện đúng thứ tự
  auth -> path/query validation -> freshness -> use case -> JSON; `wire.rt` sinh đúng envelope
  member/page/lỗi. `snapshot.rt` nạp TSV; `snapshot.example.tsv` là dữ liệu synthetic.
- Crypto/auth: `crypto.rt` (SHA-256, HMAC-SHA256), `base64url.rt`, `auth.rt` (JWT HS256,
  Bearer/cookie, exp/nbf, từ chối aud, userId dạng số hoặc chuỗi).
- Harness: **3.002 dòng `.rt`**, 12 nhóm test, 167 điểm assertion; gồm vector SHA-256/HMAC,
  JWT hợp lệ/hết hạn/nbf/aud/sai khoá/userId xấu/cookie, snapshot parser, HTTP parser và
  service tests với snapshot synthetic.
- Rattle compiler (prebuilt cùng commit `3237c1496`):
  - `rattle-run --unproved`: exit 0, in `organization-core: all Rattle assertions passed` (~4,2 giây).
  - `rattle-run --proved`: exit 0, in cùng dòng (~10 phút 44 giây; 26m4s user, 3m36s sys; QEMU TCG).
- HTTP thật qua curl trong VM (server binary `--serve`, snapshot synthetic, `ORG_READ_MAX_LAG_SECONDS=600000`):
  - `/up` -> 200 `{"status":"ok"}`.
  - list org 2 bằng owner kế thừa (userId 100): 200, envelope `{data:{data,total,page,limit,totalPages}}`,
    ba member id 20/21/22, đúng 11 key của member và 3 key của user.
  - `?role=VIEWER` -> chỉ member id 20; get member 21 bằng user 200 -> 200.
  - thiếu token -> 401 `{"error":"Unauthorized"}`; orgId `abc` -> 400 ZodError.
  - outsider 999 -> 404 `ORG_NOT_FOUND`; cookie `studio_session` -> 200.
- Chưa chạy contract-tests Rust (cần fixture Postgres/D1), chưa có parity tuyên bố, chưa có
  HS384/HS512, TLS, hay reload snapshot; đây là product slice experimental, không phải bản thay
  production đã được chứng minh.

## Hệ quả
- P1 product phase 1 vẫn không thay production Rust đang chạy cho tới khi có parity test xanh trên
  đúng binary và adapter dữ liệu thật.
- Rattle vẫn là research preview, không security audit; vì vậy bản product chỉ được coi là
  experimental cho tới khi qua kiểm chứng vận hành và bảo mật.
- Mỗi lần thay đổi code, chạy Rattle `--unproved`, `--proved` và test HTTP thực trong VM x86-64
  Linux; ghi kết quả vào ADR-005/ADR-006 trước khi nói đã xong.
