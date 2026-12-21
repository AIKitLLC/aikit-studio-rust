# ADR-005: Rattle thay Rust — thử nghiệm organization-core và mở public

Trạng thái: ghi nhận ngày 2026-12-19 theo yêu cầu của Tony: dùng
[anthropics/rattle](https://github.com/anthropics/rattle) thay Rust để viết repo và đưa repo
thành public. Đây là một phần đã kiểm chứng; **không** tuyên bố toàn bộ production đã chuyển
sang Rattle.

Cập nhật 2026-12-19 (sau báo cáo đầu): Tony chọn phương án 2 — **chấp nhận bản Rattle chỉ để
nghiên cứu, không dùng production, không cam kết parity**. Bản port vì vậy tiếp tục mở rộng như
thí nghiệm; Rust vẫn là implementation tham chiếu.

Cập nhật 2026-12-20: Tony yêu cầu "Làm product luôn đi nhé, dùng MCP đầy đủ đi". Phạm vi product
được mở lại theo ADR-006; các số liệu trong ADR này là mốc lịch sử ngày 19/12.

## WHY
AI Kit Studio P1 hiện chạy bằng Rust trên Laravel for Rust, đọc Postgres, có bộ chép D1 và test
hợp đồng. Rattle là ngôn ngữ mới của Anthropic, hướng tới chứng minh tính đúng đắn; thử nó trên
luật thật của organization để biết Rattle làm được gì và chưa làm được gì. Repo được mở public
theo yêu cầu của Tony, sau khi quét credential. Mục tiêu không phải thay một service đang chạy
bằng một bản chưa được chứng minh hay chưa kiểm thử parity.

## Sự thật đã kiểm (2026-12-19)
- Upstream `anthropics/rattle` ở commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` (2026-12-17).
  README ghi: "Research preview. Not maintained and not accepting contributions." và cảnh báo
  Rattle chưa được security audit, không nên dùng để deploy hay kiểm chứng code không tin cậy.
- Rattle chỉ phát executable cho x86-64 Linux (AVX2). README nói cần 16 GiB RAM, khoảng 10 GB đĩa;
  build compiler từ source 4–6 giờ trên 12 core với 32 GiB RAM. Không có release chính thức. Máy
  làm việc là Apple M1, 16 GiB RAM, không phải x86-64.
- Hệ sinh thái còn thiếu: không có package manager, proc macro, build script; thư viện std không
  có HTTP client/server đầy đủ, JSON, driver Postgres, JWT hay HMAC. Trong `rattle/library/`,
  thư mục `third_party/postgresql` chỉ có một file xử lý UTF-8; `third_party/tokio` chỉ có LICENSE.
  P1 hiện dựa vào laravel-rust 0.4.0, axum, Tokio, reqwest, sqlx/Postgres, jsonwebtoken, hmac, sha2.
- Vì vậy chưa thể thay repo Rust bằng Rattle mà vẫn giữ API, xác thực JWT/cookie, đọc Postgres, bộ
  chép D1->Postgres và các contract test. Viết lại các phần đó trong Rattle lúc này là một dự án
  lớn, chưa có bằng chứng parity và không có đường deploy an toàn.

## Đã làm
- Thêm [`rattle/organization-core`](../../rattle/organization-core/README.md): bản port bằng
  **Rattle Rust dialect** (`#![dialect(Rust)]`) của luật domain, use case đọc member, helper sync
  thuần, thuật toán pull/reconcile, ép kiểu input HTTP và parser query HTTP trong P1.
  - `role.rt`: `MemberRole` (parse bốn role, rank, OWNER/ADMIN inheritance, max).
  - `lineage.rt`: `OrgNode`, `LineageOptions`, `path_ids`, `ids_to_load`, `walk` (fail closed
    trước org thiếu/inactive/deleted/SYSTEM, dừng vòng lặp), `effective_role`.
  - `sync.rt`: `Watermark`, `start_from` (lookback 5 phút hoặc 2x batch trước), `is_fresh`,
    `ChangeTable`, `IdTable` và các struct row.
  - `errors.rt`: `ReadError` -> `WireError` (404/500, ORG_NOT_FOUND/MEMBER_NOT_FOUND).
  - `views.rt`: view structs và `total_pages`.
  - `port.rt`: `StoreError`, `ListMembersQuery`, trait `OrgReadStore` (bản sync của port Rust).
  - `app.rt`: `effective_role_in`, `list_members`, `get_member` — kiểm quyền trước, ORG-HR-04
    fail closed, member khác org trả `MemberNotFound`.
  - `memory_store.rt`: adapter trong bộ nhớ cùng bộ lọc role/search/page với
    `modules/organization/tests/support/mod.rs`.
  - `sync_flow.rt`: trait `SyncSource`/`SyncSink`, `pull_once` (watermark + lookback, page, users
    trước members, lưu watermark, `mark_pull_done`) và `reconcile_once` (hard delete, refresh
    user, safety stop khi nguồn rỗng hoặc vượt `max_gone_ratio`).
  - `sync_memory.rt`: `MemorySource`/`MemorySink` cho test, theo các ca `tests/sync.rs`.
  - `http_input.rt`: `js_number`, `positive_int`, `path_id` — ép kiểu giống `Number()`/zod của
    route cũ.
  - `query.rt`: `list_query` + decoder `application/x-www-form-urlencoded` nhỏ (`+`, `%HH`),
    role/page/limit/search với default và lỗi zod-style. UTF-8 không hợp lệ fallback về chuỗi
    gốc — cố ý không cam kết parity cho trường hợp này.
  - `main.rt`: harness 9 nhóm, 108 câu lệnh assert, 1822 dòng `.rt`; gồm 12 ca domain, các ca
    use-case từ `tests/use_cases.rs` (paging, quyền kế thừa, member đã xoá, org inactive, role
    LEGACY, get_member khác org, trang rỗng, lọc role/search), các ca sync-flow (page, idempotent,
    lookback bắt commit trễ, soft delete, reconcile hard delete + refresh user, chặn xoá oan),
    ca ép kiểu input HTTP (radix, số mũ, Infinity/NaN, giới hạn an toàn), ca parser query
    (`role`/`page`/`limit`/`search`, lặp key, percent/plus, danh sách giá trị xấu) và ca biên.
- Chạy kiểm chứng trong VM x86-64 Linux tạm (QEMU TCG) bằng prebuilt **không chính thức**
  [mikamika06/rattleup rattle-3237c1496](https://github.com/mikamika06/rattleup/releases/tag/rattle-3237c1496),
  build từ đúng commit upstream; archive `.tar.zst` có SHA-256
  `71fce15c5c67b74e81a5236d9e5d1a3018adb6ad7244cd82bafa6cd810b3d78f` đã khớp khi tải.
  Không tải binary này vào repo và không dùng nó trong production; đây chỉ là công cụ thử nghiệm.
- Kết quả đo trong VM:
  - `rattle-run --unproved` exit 0, in `organization-core: all Rattle assertions passed` (3,5 giây).
  - `rattle-run --proved` exit 0, in cùng dòng đó (6 phút 23 giây, 17m23s user, 3m40s sys;
    đây là thời gian QEMU TCG, không phải benchmark native).
  - `--proved` là phán quyết bộ nhớ/an toàn của Rattle cho crate này; nó không phải chứng minh
    functional correctness của API và không thay contract test Rust.
  - Lệnh đã chạy trong VM (với `RATTLE_HOME` trỏ tới prebuilt):
    `rattle-run --proved /home/tonyaikitllc.guest/work/organization-core`.
- Quét cây làm việc và toàn bộ 11 commit: không thấy credential thật, private key hay token dịch vụ.
  Các chuỗi `contract-test-secret`, `contract-test-worker-service-token` là secret test giả đã có
  từ trước. Đã xoá khỏi HEAD các artifact sinh tự động `.wrangler/tmp` và `__pycache__`; lịch sử
  cũ vẫn còn chúng (nội dung chỉ là bundle/dev source, không có secret).

## Quyết định
- **Không** thay production P1 bằng Rattle ở thời điểm này. `modules/organization`, `apps/studio-api`,
  `contract-tests` và Worker giữ nguyên. Không deploy bản Rattle.
- Repo `AIKitLLC/aikit-studio-rust` được đưa public theo yêu cầu; code hiện ghi `UNLICENSED`
  (public đọc được, không phải giấy phép mã nguồn mở). Nếu muốn open-source thực sự, cần chọn
  giấy phép riêng.
- `rattle/organization-core` là bằng chứng thử nghiệm: domain, sync helper, ba use case đọc
  member (qua trait `OrgReadStore` + adapter trong bộ nhớ), thuật toán pull/reconcile (qua
  source/sink trong bộ nhớ), ép kiểu input HTTP và parser list query đã chạy và qua `--proved`
  bằng Rust dialect của Rattle. Nó không nối vào HTTP/Postgres/D1, không có auth thật hay adapter
  production, không phải bản viết lại của service.

## Còn thiếu để chuyển hẳn sang Rattle
1. Rattle cần được maintain, security audit và có đường build chính thức trên máy phát triển / CI.
2. Cần thư viện hoặc FFI đã kiểm chứng cho HTTP, JSON, Postgres, JWT/HMAC/SHA-256, TLS.
3. Cần port adapter, auth, copier, migration; sau đó chạy lại parity 14 ca + 372/372 câu trả lời
   và các measurement trước khi bàn deploy.
4. Quyết định giấy phép mã nguồn mở nếu "public" cũng có nghĩa là cho phép tái sử dụng.

## Nguồn
- <https://github.com/anthropics/rattle> — README, `rattle/README.md`, `rattle/docs/GUIDE.md`.
- <https://github.com/mikamika06/rattleup/releases/tag/rattle-3237c1496> — prebuilt không chính thức
  dùng cho thử nghiệm; nguồn và cảnh báo trong README của rattleup.
- [`rattle/organization-core/README.md`](../../rattle/organization-core/README.md) — cách chạy.
- `modules/organization/src/domain/{role,lineage,errors,views}.rs`, `modules/organization/src/sync/{watermark,lag,rows}.rs`.
