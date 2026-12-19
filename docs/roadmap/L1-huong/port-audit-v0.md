# Port Audit v0: mẫu báo cáo và một ví dụ đã điền

Bản nháp đầu, riêng tư, viết ngày 2026-12-19 (giờ CST). Chưa gửi khách, chưa đăng ở đâu.
Ký hiệu: "suy luận" là điều em tự suy ra, chưa có nguồn đo. "chưa xác minh" là điều chưa đọc hay đo được.

## 1. WHY

Kế hoạch ngày 1/12/2026 ("Kế hoạch Laravel Rust cho AI Kit") chấm Port Audit 84/100, cao nhất trong 5 lựa chọn, vì khách Laravel PHP cần câu trả lời "chuyển sang Laravel for Rust có đáng không, tốn bao nhiêu" ngay khi tin còn nóng, và ta bán được trước khi framework ra bản stable. Port Audit dùng lại phễu Audit A $199 (cf-migration-toolkit), cùng giá và điều khoản hoàn tiền, nên không phải dựng phễu mới. Rủi ro thật: Audit A đã gửi 10/12 mail mà chưa có lead nào (số liệu ngày 1/12), nên nhu cầu chưa được chứng minh. Anh muốn chạy nhiều lựa chọn song song và chọn bằng số liệu; file này là bước đầu của lựa chọn Port Audit: có mẫu báo cáo, có một ví dụ thật, và biết bước tiếp theo nên là gì.

## 2. Mẫu báo cáo khách nhận

Mỗi mục ghi: nội dung là gì, và đo thế nào. Mọi con số trong báo cáo phải có nguồn (file:dòng trong repo của khách, hoặc trang docs ở đúng phiên bản Laravel for Rust đang dùng) và ngày đọc.

### 2.0 Phạm vi
- Nội dung: repo và commit SHA của khách, phiên bản PHP và laravel/framework, phiên bản Laravel for Rust dùng để so (pin chính xác, ví dụ `=0.4.0`), ngày đọc.
- Đo: đọc `composer.json` và `composer.lock` ở đúng commit; đọc crates.io để lấy bản Laravel for Rust mới nhất trong ngày.

### 2.1 Tóm tắt một trang
- Nội dung: tỉ lệ mục chuyển được theo từng loại (route, model, job, package); 3 chỗ chặn lớn nhất; khoảng công sức; khuyến nghị một trong ba: chuyển hết, chuyển dần (strangler, bản cũ vẫn chạy phần chưa chuyển), hoặc chưa nên chuyển.
- Đo: tổng hợp từ 2.2 đến 2.6, không thêm số mới ở đây.

### 2.2 Bảng ánh xạ route, model, job, package
- Nội dung: mỗi dòng một mục.

| Cột | Ghi gì |
|---|---|
| Mục PHP | tên route, model, job hoặc package |
| Bằng chứng | file:dòng trong repo khách |
| Tương ứng bên Rust | trang docs của Laravel for Rust ở đúng tag đang pin |
| Trạng thái | Chuyển được / Chuyển được nhưng viết lại / Chưa có bên Rust / Chặn / Chưa xác minh |
| Mức công | S / M / L / X (mục 2.4) |
| Ghi chú | hành vi lạ cần contract test (xem "bài học P1" bên dưới) |

- Đo: liệt kê từ code, không đoán: route từ `routes/*.php` (nếu chạy được app thì thêm `php artisan route:list`, cờ JSON cần kiểm lại theo phiên bản Laravel của khách); model từ `app/Models`; job là class có `ShouldQueue`; package từ `composer.lock`. Cột "Tương ứng bên Rust" lấy từ bảng tra dưới đây, cập nhật mỗi khi Laravel for Rust ra bản mới.

Bảng tra dùng chung, Laravel PHP → Laravel for Rust 0.4.0. Nguồn: thư mục `docs/` của repo laravel/rust-framework ở tag `v0.4.0`, đọc 2026-12-19 khoảng 09:14 CST.

| Khái niệm Laravel PHP | Ở 0.4.0 | Trạng thái ban đầu |
|---|---|---|
| Routing, middleware, request, response, CSRF, rate limiting | có trang routing, middleware, requests, responses, csrf, rate-limiting | Chuyển được |
| Validation | có trang validation | Chuyển được (0.4.0 đổi API rule, xem upgrade.md) |
| Eloquent model, quan hệ, scope, phân trang | có trang models (ORM có belongs_to, scope, paginate) | Chuyển được nhưng viết lại (struct Rust có kiểu) |
| Migration, factory, seeding | có trang migrations, factories, seeding | Chuyển được nhưng viết lại |
| Database | PostgreSQL, MySQL, MariaDB, SQLite (database.md) | SQL Server, D1 và DB khác: Chặn |
| Queue và job | có trang queues: driver database, redis, sqs, cloud (queue có quản lý của Laravel Cloud), sync, discard | Chuyển được; Beanstalkd không có trong danh sách driver |
| Scheduler, cache, mail, notification, event, broadcasting (Reverb), filesystem (S3), HTTP client, console, logging, encryption, hashing, session, redis, container | có trang cùng tên | Chuyển được nhưng viết lại |
| Blade | không có trang blade; có views và templates dùng MiniJinja | Chuyển được nhưng viết lại toàn bộ view |
| Inertia | có trang inertia | Chuyển được |
| Scout | có trang search (engine database, Typesense, ...) | Chuyển được nhưng viết lại |
| Sanctum, Passport, Socialite, Cashier, Horizon, Livewire, Pennant, Telescope, Pulse, localization | không tìm thấy trang theo tên đoán | Chưa xác minh. Không có trang theo tên không có nghĩa là không có tính năng: blog ngày 1/12 có nhắc OAuth và feature flags. Trang authentication có ví dụ tự viết guard cho API token. |
| Octane | không cần, app Rust là một binary chạy lâu (suy luận) | Không áp dụng |

### 2.3 Danh sách "chưa có bên Rust"
- Nội dung: mỗi mục ghi: là gì, vì sao chưa có (bằng chứng: không có trong docs ở tag đang pin, hoặc driver không hỗ trợ), và ba cách xử lý kèm cái giá: tự viết; giữ ở bản PHP sau một gateway (strangler); chờ bản Laravel for Rust sau.
- Đo: mục nào ở 2.2 có trạng thái "Chưa có bên Rust" hoặc "Chặn" thì phải có một dòng ở đây.

### 2.4 Ước tính công sức
- Nội dung: một khoảng (thấp, cao) và độ tin cậy, không phải một con số.
- Cách tính:
  `Công = khung + dữ liệu + Σ (số mục × trọng số mức) × k`
  - khung: bộ contract test chạy được trên cả bản cũ và bản mới, auth giống hệt, công cụ tải. Làm một lần mỗi app.
  - dữ liệu: nếu DB của khách không có driver (mục "Chặn") thì phải có bộ chép hoặc chuyển DB. Ở P1 phần này lớn nhất (mục 3.4).
  - trọng số mức (ban đầu, suy luận): S = 1 (khái niệm 1:1, có trang docs), M = 3 (có tương đương nhưng API khác), L = 8 (tự viết), X = không ước tính, cần quyết định kiến trúc trước.
  - k: số ngày công cho 1 điểm. **Chưa hiệu chỉnh.** Cách hiệu chỉnh: ghi giờ thật cho từng mục khi port endpoint mẫu (mục 5, lựa chọn A). Cho tới khi có 3 lần đo, ghi khoảng ±50% (suy luận).
- Đo phụ, ghi kèm: số vòng agent sửa lỗi compile, thời gian build lạnh, số dòng code theo nhóm (khung, dữ liệu, mỗi endpoint).

### 2.5 Một endpoint đã port, đo trước và sau
- Chọn endpoint: chỉ đọc, gọi nhiều, không ghi phụ. Phải đọc handler cũ để chắc nó không ghi gì (bài học P1: getOrganization trông như đọc nhưng còn ghi "org gần đây").
- Đo giống nhau (parity) trước, nhanh hơn sau:
  1. Cùng một bộ contract test chạy trên cả bản cũ và bản mới, ghi số ca xanh và số lần chạy.
  2. So nguyên văn câu trả lời trên một bản chép dữ liệu thật, ghi "x/y giống hệt".
  3. Hiệu năng: cùng máy, cùng loại DB, cùng dữ liệu, cùng công cụ tải tốc độ cố định. Ghi p50, p95, lỗi, RAM lúc rảnh và lúc có tải, build lạnh, kích thước binary.
- Luật cho số "trước": bản cũ phải chạy trên runtime giống production (với PHP: php-fpm sau nginx, hoặc Octane nếu khách đang dùng), không dùng dev server. Bài học P1: `wrangler dev --local` hỏng dưới tải nên không so được. `php artisan serve` có cùng rủi ro (suy luận).
- Ghi rõ nơi đo. Số trên máy local không phải số cloud.

### 2.6 Rủi ro
- Nội dung bắt buộc:
  - API beta đổi: đếm thay đổi phá API giữa các bản (đọc upgrade.md và ngày phát hành trên crates.io). Cách giảm: pin chính xác phiên bản, chỉ để framework chạm một crate app, phần luật nghiệp vụ viết bằng Rust thuần.
  - Thiếu driver DB hoặc thiếu tính năng (từ 2.3).
  - Công cụ build: CLI có cài được không, xung đột feature giữa các crate.
  - Dữ liệu cá nhân bị chép thêm một nơi (cần security review trước prod).
  - Ngày stable chỉ là ước tính. Laravel viết đây "không phải bản port mù" của Laravel PHP: chuyển là viết lại theo cùng khái niệm, không copy code.

### 2.7 Chưa xác minh
- Mục bắt buộc trong mọi báo cáo: liệt kê những gì chưa đọc hay chưa đo được, kèm lý do.

### 2.8 Nguồn
- File:dòng, link, ngày giờ đọc.

### Bài học P1 cần kiểm trong mọi audit
1. Handler đọc có ghi phụ không (P1: trackRecentOrganization). Với PHP: tìm event, listener, observer chạy trong request GET (suy luận).
2. Hành vi lạ của lớp DB cũ: P1 phát hiện Prisma `contains` trên D1 không escape `%` và `_` (ct_m14). Chỉ tìm ra khi chạy test trên bản cũ. Với PHP: collation và phân biệt hoa thường của MySQL là chỗ nên test (suy luận).
3. Định dạng thời gian trộn lẫn trong DB (P1: Prisma ghi ISO, SQL thô ghi `CURRENT_TIMESTAMP`).
4. Môi trường build: CLI bị chặn, feature của framework lan sang crate khác.
5. Dev server không phải mốc hiệu năng.

## 3. Ví dụ đã điền: AI Kit Studio, module organization, lát P1

**Nói rõ trước:** ví dụ này là TypeScript (Hono Worker trên Cloudflare D1) sang Laravel for Rust 0.4.0 trên Postgres. Không phải Laravel PHP sang Rust. Phần dùng lại được cho khách: cách đo, cách chứng minh giống hệt, danh sách rủi ro, số đo bản Rust. Phần chưa có: bảng ánh xạ PHP thật (mục 3.7).

### 3.0 Phạm vi
- Bản cũ: lumilink-be commit 7732475 (`docs/contracts/organization/v1.0-p1/upstream/SOURCE`). Thư mục `src/modules/organization` có 392 file .ts, 29.298 dòng (em đếm bằng wc -l ngày 19/12, chỉ đọc). Module có 69 operation, cả Studio có 696 (`docs/STATUS.md`).
- Bản mới: repo `aikit-studio-rust`, `laravel-rust = "=0.4.0"` (`Cargo.toml`), Rust 1.100.1 (`rust-toolchain.toml`), Postgres 16.15 cùng máy (`docs/p1-measurements.md`).

### 3.1 Tóm tắt
- 2 trong 5 operation của lát P1 chạy trên bản mới, giống hệt bản cũ. 1 giữ ở bản cũ vì có ghi phụ. 2 chưa làm.
- Chỗ chặn lớn nhất: Laravel for Rust không có driver D1, nên phải dựng bộ chép D1 → Postgres.
- Khuyến nghị: chuyển dần. D1 vẫn là nơi ghi duy nhất ở P1 (`docs/adr/ADR-001-organization-data-p1.md`).

### 3.2 Bảng ánh xạ
Theo operation (`docs/contracts/organization/v1.0-p1/operations.json`):

| Operation | Trạng thái | Bằng chứng |
|---|---|---|
| listMembers `GET /api/v1/organizations/{orgId}/members` | Đã chuyển, giống hệt | 13 ca: ct_m01 đến ct_m07, ct_m09 đến ct_m14 |
| getMember `GET .../members/{memberId}` | Đã chuyển, giống hệt | ct_m06, ct_m08 |
| getOrganization `GET /api/v1/organizations/{id}` | Giữ ở bản cũ: handler còn ghi "org gần đây" | operations.json `why_old`, ADR-003 mục 3 |
| updateMemberRole `PUT .../role` | Chưa bắt đầu | operations.json `note` |
| removeMember `DELETE .../members/{memberId}` | Chưa bắt đầu | operations.json `note` |

Theo thành phần:

| Bản cũ | Bản mới | Trạng thái |
|---|---|---|
| Router Hono + zod | Router Laravel; đọc query thô để chép đúng cách zod ép kiểu (`apps/studio-api/src/http/params.rs`) | Chuyển được nhưng viết lại |
| Xác thực JWT (Bearer rồi cookie) | `apps/studio-api/src/http/auth.rs` | Chuyển được nhưng viết lại (ct_m09, ct_m11) |
| Luật role, kế thừa từ org cha | `modules/organization`, Rust thuần, không framework | Chuyển được |
| Prisma trên D1 | Postgres read model + bộ chép | Chặn → bộ chép (ADR-004) |
| wrangler / laravel CLI | `cargo run -p studio-api` | CLI không cài được (ADR-003 mục 2) |

### 3.3 Chưa có bên Rust
| Mục | Vì sao | Cách đã xử lý |
|---|---|---|
| Driver D1 | Laravel for Rust hỗ trợ PostgreSQL, MySQL, MariaDB, SQLite (database.md ở v0.4.0) | Worker chỉ đọc trên D1 + app kéo mỗi 15 giây + reconcile mỗi đêm (README, ADR-004) |
| Chạy trên Cloudflare Workers | Framework dựa trên Tokio, sqlx, không có đích wasm (kế hoạch 1/12) | Không ở lại Workers; nơi deploy chưa chọn |
| Laravel CLI | `laravel.com/install.sh` bị mạng máy làm việc chặn (403), CLI không có trên crates.io | Dùng cargo (ADR-003 mục 2) |
| Chỗ ghi "org gần đây" | P1 chỉ có một nơi ghi là D1 | getOrganization ở lại bản cũ |

### 3.4 Công sức
Số đếm từ repo, wc -l ngày 19/12, không tính file sinh ra trong `.wrangler/`:

| Nhóm | Dòng | Tỉ lệ |
|---|---|---|
| Bộ chép (sync, Worker đọc, test chép) | 1.488 | 36% |
| App HTTP (`apps/studio-api`, trừ phần chép) | 889 | 22% |
| Luật nghiệp vụ (`modules/organization`, trừ phần chép) | 785 | 19% |
| Khung contract test, công cụ tải, so sánh | 549 | 13% |
| Ca contract test (`ct_members.rs`) | 375 | 9% |
| Tổng | 4.086 | |

- 4 vòng sửa lỗi compile (2 ở app, 2 ở công cụ test) (`docs/p1-measurements.md`).
- Build lạnh bản release 141 giây trên 4 core; binary 39 MB, chưa strip.
- Một bẫy build: build contract-tests chung target dir với app thì feature rustls của Laravel lan sang reqwest, công cụ tải panic khi chạy. Cách tránh: target dir riêng (README).
- Số giờ công: không ghi lại. **chưa xác minh.**
- Bài học cho mục 2.4: khung + dữ liệu chiếm khoảng 50% số dòng của lát đầu. Với app Laravel PHP dùng MySQL hay Postgres, phần dữ liệu có thể gần bằng 0 vì driver có sẵn (suy luận).

### 3.5 Endpoint đã port: listMembers
Parity:
- 14/14 ca test xanh trên cả bản cũ (lumilink-be 7732475 trên `wrangler dev --local`) và bản mới, mỗi bên 3 lần, khoảng 13:10 UTC ngày 19/12 (07:10 CST) (`docs/p1-measurements.md`, `docs/contracts/organization/v1.0-p1/CHANGELOG.md`).
- 372/372 câu trả lời giống hệt trên 62 org (list, get, lọc role, người ngoài), dữ liệu D1 chạy local. Prod có 111 org, chưa so trên prod (ADR-004).
- Độ trễ chép: một member bị xoá ở bản cũ biến mất ở bản mới sau 4,1 giây (khi thử kéo mỗi 5 giây).

Bản mới (Postgres cùng máy, không phải cloud):

| Chỉ số | Kết quả | Chỉ tiêu v1.1 |
|---|---|---|
| p95, list 20 member | 1,73 ms ở 50 req/s (30 giây), 1,10 ms ở 200 req/s (15 giây), 0 lỗi | ≤ 80 ms |
| RAM lúc rảnh | 22,6 MB | ≤ 32 MB |
| RAM ở 50 req/s | 24,7 MB (VmHWM) | ≤ 64 MB |
| Build lạnh | 141 giây | ≤ 6 phút |
| Vòng sửa compile | 4 | ≤ 5 |
| Cache hit | chưa làm (ADR-003 mục 5) | ≥ 70% |

Bản cũ: **không có số "trước" dùng được.** Dưới cùng công cụ tải ở 50 req/s, `wrangler dev --local` lỗi 1.457/1.500 request, workerd 384 MB. Đây là dev server, không phải runtime hiệu năng, nên không được trích làm so sánh cũ và mới (`docs/p1-measurements.md`). Muốn so thật phải đo Cloudflare thật với nơi deploy thật, mà việc này đang dừng (mục 4).

Để tham khảo, không phải số của mình: Laravel tự đo app nhỏ ngày 1/12: 1.774 so với 97 req/s, RAM 16 so với 134 MB ở 50 req/s (blog benchmark, trích trong kế hoạch 1/12).

### 3.6 Rủi ro đã gặp
- API beta đổi: crates.io cho thấy 0.1.4 (1/12 21:48 UTC) → 0.2.0 (4/12) → 0.3.0 (8/12) → 0.4.0 (16/12 16:08 UTC). upgrade.md ở 0.4.0 ghi 7 thay đổi phá API trong 12 ngày (ADR-003 mục 1). Luật dừng của kế hoạch ("quá 3 thay đổi phá API trong 2 tuần") đã chạm. Cách giảm: pin `=0.4.0`, chỉ `apps/studio-api` chạm framework.
- Rust tối thiểu 1.99 cho mọi bản từ 0.1.0 đến 0.4.0 (crates.io).
- Email người dùng được chép thêm vào Postgres: cần security review trước prod (ADR-003 mục 4).
- Điều kiện cổng P2 "ORG_AUTHZ_MODE vẫn off" chưa chắc đúng trên prod (ADR-001 phụ lục A).
- Chỉ tiêu cache đặt trước khi có số đo; có thể bỏ nếu p95 trên cloud vẫn thấp (suy luận, ADR-003 mục 5).

### 3.7 Phần PHP còn thiếu (chưa làm)
- Quét một app Laravel PHP công khai có thật và điền mục 2.2 đến 2.6 cho nó.
- Ứng viên (mới đọc composer.json, chưa quét): BookStackApp/BookStack (MIT, laravel/framework ^v13.35.0, PHP ^8.3.0, 32 package trong require) và koel/koel (MIT, laravel/framework ^13.0, PHP >=8.3, 49 package). Đọc 2026-12-19 09:15 CST.
- Port một endpoint đọc, đo "trước" trên php-fpm, "sau" trên Laravel for Rust, cùng máy, cùng DB.
- Ghi giờ công từng mục để hiệu chỉnh k ở mục 2.4.

## 4. Chưa xác minh

- Số trên cloud: chưa có. Ngày 19/12 anh chốt "Ko cần tài khoản cloud. ở private trước", nên không có Laravel Cloud, không deploy. Mọi số ở mục 3.5 là số local.
- Nhu cầu: con số 10/12 mail, 0 lead là của ngày 1/12. Tình hình Audit A hôm nay em chưa đọc. Chưa có khách Laravel PHP nào nói sẽ trả $199 cho Port Audit.
- Bảng ánh xạ PHP thật: chưa quét app PHP nào.
- Giờ công P1 và hằng số k: chưa có.
- Các tính năng trong bảng tra ghi "Chưa xác minh" (Sanctum, Passport, Socialite, Cashier, Horizon, Livewire, Pennant, Telescope, Pulse, localization): em chỉ đoán tên file docs; có thể nằm dưới tên khác.
- Nhánh main của rust-framework sau 0.4.0: `docs/upgrade.md` trả 404 trên main nhưng có ở tag v0.4.0. Có thể đã đổi tên hoặc chuyển chỗ (suy luận). Bảng tra dựa trên tag v0.4.0, khớp bản đang pin.
- Ngày stable: Laravel hẹn "khoảng 6 đến 8 tuần" sau 1/12, tức khoảng 12/1 đến 26/1/2027 (tự tính trong kế hoạch 1/12).
- Giá Laravel Cloud: ADR-004 dùng bản lưu ngày 28/10; laravel.com chặn máy làm việc nên chưa đọc lại.
- So trên dữ liệu prod (111 org): chưa làm.

## 5. Chấm điểm bước tiếp theo của Port Audit

Lựa chọn:
- **A.** Quét một app Laravel PHP công khai (BookStack hoặc koel), điền mẫu này, port một endpoint đọc, đo trước (php-fpm) và sau trên máy làm việc. Riêng tư, $0, không gửi gì ra ngoài.
- **B.** Viết bản nháp landing page và mail cho Port Audit trong phễu Audit A.
- **C.** Chờ Laravel for Rust stable rồi mới làm tiếp.

Tiêu chí, trọng số (tổng 100), điểm 0 đến 10, tổng = Σ (trọng số × điểm) / 100:

| Tiêu chí (trọng số) | A | B | C |
|---|---|---|---|
| Khớp WHY: có bằng chứng thật để bán Port Audit (25) | 9 | 6 | 3 |
| Cho dữ liệu nhu cầu (20) | 3 | 4 | 1 |
| Tự làm được, $0, không chạm ranh giới của anh (15) | 9 | 7 | 10 |
| Đảo ngược được, ảnh hưởng hẹp (10) | 10 | 8 | 9 |
| Dựa trên nguồn mới nhất (15) | 9 | 5 | 6 |
| Thời gian ra kết quả (15) | 7 | 8 | 1 |
| **Tổng** | **7,60** | **6,10** | **4,40** |

Tiêu chí "nguồn mới nhất" làm theo luật của anh: nguồn mới nặng hơn nguồn cũ. A dựa trên docs tag v0.4.0 (16/12) và số đo P1 (19/12). B phải dựa vào benchmark của chính Laravel ngày 1/12 vì mình chưa có số PHP. C dựa trên ước tính ngày stable từ 1/12.

**Chọn A, 7,60.** WHY:
- Mẫu báo cáo hiện chỉ có ví dụ TypeScript. Khách có app PHP. Không có ví dụ PHP thì không có gì thật để bán hay để đưa lên trang.
- A đúng là bước P2 của kế hoạch 1/12 ("Port Audit v0, chạy thử trên một app Laravel PHP mẫu công khai"); cửa sổ P2 kết thúc 31/12/2026.
- A cho số giờ công thật để hiệu chỉnh mục 2.4, và cho số "trước" đo đúng cách (php-fpm), thứ P1 không có.
- A nằm trong lời anh 19/12: riêng tư, không cần tài khoản cloud.

Loại B (6,10): bản nháp tự nó không cho dữ liệu nhu cầu; đăng hay gửi cần anh duyệt. Không có ví dụ PHP thì trang chỉ trích được số của Laravel, mà kênh Audit A đã 0 lead sau 10 mail. Làm B ngay sau A sẽ mạnh hơn: trang có báo cáo mẫu thật.

Loại C (4,40): WHY gốc là bán trước stable. Chờ 4 đến 6 tuần là bỏ cửa sổ đó, và không học được gì trong lúc chờ.

Độ nhạy: tăng trọng số nhu cầu lên 35 (WHY 25, tự làm 10, đảo ngược 5, nguồn mới 10, thời gian 15) thì A 6,65, B 5,70, C 3,30, A vẫn thắng. B chỉ thắng nếu điểm nhu cầu của B trên 6,7, điều một bản nháp chưa đăng không đạt được.

Việc cho A (chưa làm, cho phiên sau): máy làm việc cần PHP 8.3 trở lên và php-fpm để đo "trước", cài từ registry chính thức của hệ thống; clone repo công khai vào thư mục tạm, chỉ đọc.

## 6. Nguồn

File trong repo này (đọc 2026-12-19, khoảng 09:10 CST):
- `README.md`
- `docs/STATUS.md`
- `docs/p1-measurements.md`
- `docs/adr/ADR-001-organization-data-p1.md`, `docs/adr/ADR-003-p1-build-choices.md`, `docs/adr/ADR-004-org-read-copier.md` (không có file ADR-002 trong `docs/adr/`)
- `docs/contracts/organization/v1.0-p1/operations.json`, `CHANGELOG.md`, `upstream/SOURCE`
- `contract-tests/tests/ct_members.rs`
- `Cargo.toml`, `rust-toolchain.toml`, `apps/studio-api/Cargo.toml`, `apps/studio-api/src/http/params.rs`
- Số dòng: wc -l trên `apps/`, `modules/`, `workers/`, `contract-tests/`, bỏ `.wrangler/`.

Repo cũ, chỉ đọc: `/home/claude/lumilink-be` (commit 7732475), đếm file và dòng trong `src/modules/organization`.

Tài liệu nội bộ:
- Claude Doc "Kế hoạch Laravel Rust cho AI Kit" (1/12/2026, rev 9), https://claude.ai/artifact/HcbmTKsqLCkT1MozWPwEZk, đọc 2026-12-19 khoảng 09:16 CST.

Web:
- https://crates.io/api/v1/crates/laravel-rust, đọc 2026-12-19 09:13 CST: bản mới nhất 0.4.0 (16/12 16:08 UTC), danh sách ngày phát hành, Rust tối thiểu 1.99.
- https://raw.githubusercontent.com/laravel/rust-framework/main/README.md, đọc 09:14 CST.
- `https://raw.githubusercontent.com/laravel/rust-framework/v0.4.0/docs/<trang>.md` cho các trang upgrade, database, queues, models, views, templates, authentication, search, broadcasting, deployment, container và kiểm tồn tại các trang khác trong bảng tra, đọc 09:14 đến 09:15 CST.
- https://raw.githubusercontent.com/BookStackApp/BookStack/development/composer.json và https://raw.githubusercontent.com/koel/koel/master/composer.json, đọc 09:15 CST.

Không đọc được:
- laravel.com (blog, docs, giá Laravel Cloud): mạng máy làm việc chặn (403).
- docs.rs: bị chặn (403).
- GitHub API (liệt kê thư mục docs): không có quyền trong phiên này, nên danh sách trang docs là kiểm theo tên đoán.

Trọng số nguồn khi hai nguồn khác nhau: số đo P1 và crates.io (19/12) > docs tag v0.4.0 (16/12) > kế hoạch 1/12 > benchmark của Laravel 1/12 (bên bán tự đo, app nhỏ). Ví dụ: kế hoạch ghi bản mới nhất 0.1.4, nay đã là 0.4.0.
