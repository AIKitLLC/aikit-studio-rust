# Bản nháp issue cho Laravel for Rust (chưa đăng)

Trạng thái: chỉ là bản nháp riêng tư. Chưa đăng, chưa comment, chưa mở PR. Đăng công khai cần anh Tony nói "đăng" cho từng bản.
Soạn: 2026-12-19, khoảng 9:20 sáng CST.

## 1. WHY

- Anh muốn chạy song song nhiều phương án cho việc viết lại AI Kit Studio bằng Laravel for Rust, rồi chọn theo số liệu. Một phương án là học và đóng góp ngược lên upstream.
- Mục tiêu open-source của anh: tăng ảnh hưởng bằng cách đóng góp vào repo có nhiều người dùng. Laravel for Rust mới ra (1/12/2026), đang beta, maintainer đang nhận nhiều issue. Một issue có repro thật, nhỏ, sửa được bằng 1 dòng là cách vào cửa tốt nhất: dễ được nhận, mở đường cho PR đầu tiên.
- Chi phí không làm: các lỗi này mình đã trả giá (một buổi gỡ lỗi panic, một Worker chép dữ liệu riêng). Nếu không báo, người sau gặp lại, và mình mất một cơ hội đóng góp có bằng chứng sẵn.
- Ràng buộc (theo MEMORY kênh): Laravel Rust đang ở nhóm P3. Vì vậy chỉ chọn bản nào công sức gần bằng 0 (repro đã có), không mở thêm việc lớn.
- Quy tắc riêng tư: bản tiếng Anh không nhắc tên repo, AI Kit Studio, hay chi tiết nội bộ nào.

## 2. Từng vấn đề

Phiên bản dùng trong mọi bản nháp: Rust 1.100.1 (rustc 20ddd0171, 2026-11-25), laravel-rust 0.4.0, reqwest 0.13.5, rustls 0.23.49, Linux x86_64.

### Vấn đề 1: feature rustls của Laravel làm reqwest của crate khác panic

**Đã thấy gì (truy tới file trong repo, đọc 2026-12-19 9:05 sáng CST):**
- `README.md`: "Build `contract-tests` in its own target dir ... built together with the app, Laravel's rustls feature leaks into reqwest and the load tool panics on start."
- `Cargo.toml` (workspace): `laravel-rust = "=0.4.0"`, `reqwest = { version = "=0.13.5", default-features = false, features = ["json"] }`.
- `contract-tests/Cargo.toml`: dùng reqwest, không bật TLS. `apps/studio-api/Cargo.toml`: dùng `laravel-rust` với `database-postgres`.
- `cargo tree --offline -e features -i reqwest` trên cả workspace: reqwest có `rustls-no-provider`, `__rustls`, `__tls`, `multipart`, `stream`. Chỉ riêng `-p contract-tests`: reqwest chỉ có `json`.
- Nguồn bật feature: `laravel-rust-client 0.4.0` khai báo `reqwest = { version = "0.13", default-features = false, features = ["rustls-no-provider", "multipart", "stream"] }`. `laravel-rust` kéo `laravel-rust-client` kể cả khi `default-features = false`.
- Chỗ panic: `reqwest-0.13.5/src/async_impl/client.rs:2501`, hàm `default_rustls_crypto_provider()`: khi bật `__rustls` mà không có `__rustls-aws-lc-rs` và chưa ai cài provider thì panic, kể cả client chỉ gọi http://.
- Laravel tự biết: `laravel-rust-core-0.4.0/src/tls.rs` có `install_crypto_provider()` cài aws-lc-rs lúc boot, comment ghi "Building any reqwest client without a provider panics, even for plain HTTP". App Laravel không sao; binary khác trong cùng workspace (công cụ tải, client test) thì panic.

**Repro tối giản, chạy lại hôm nay trong /tmp (không đụng target của repo):**
- Workspace 2 crate: `app` (chỉ phụ thuộc `laravel-rust =0.4.0`, `default-features = false`), `tool` (reqwest `=0.13.5`, `default-features = false`, `json`, main gọi `reqwest::Client::new()`).
- `cargo build --workspace` rồi chạy `target/debug/tool`: panic "No rustls crypto provider is configured...", exit 101 (9:10 sáng CST).
- `cargo run -p tool`: in "tool: client built", exit 0.
- Thử cách sửa bằng `[patch.crates-io]`: đổi `rustls-no-provider` thành `rustls` trong bản chép của `laravel-rust-client`. Build lại cả workspace: tool chạy được, exit 0. Feature mới duy nhất được biên dịch: `hyper-rustls/aws-lc-rs`. Cargo.lock thêm dòng quinn nhưng quinn không được biên dịch (`cargo tree -i quinn` trống).
- Phát hiện phụ (nên sửa câu chữ README, em không sửa vì chỉ được ghi file này): nguyên nhân là build chung một lệnh cargo, không phải dùng chung target dir. `cargo run -p tool` trên cùng target dir vẫn chạy đúng.

**Upstream:**
- Chưa thấy issue nào trùng. Đã tìm: danh sách issue mở của laravel/rust-framework (bản lưu 2026-12-02 00:58 sáng CST, 14 issue mở, không có rustls) https://github.com/laravel/rust-framework/issues ; tìm web "laravel rust-framework rustls crypto provider reqwest", "laravel/rust-framework rustls-no-provider", câu panic + "laravel" (9:10 đến 9:20 sáng CST): không có kết quả của Laravel.
- Trang tìm kiếm issue của GitHub bị robots chặn, nên issue mở sau 3/12 thì **chưa xác minh** (kết quả web cho thấy repo đã có issue số #1330).
- Liên quan phía reqwest: https://github.com/seanmonstar/reqwest/issues/2924 (bản lưu 2026-09-27): maintainer hứa sửa thông báo panic và thêm tài liệu. Bản 0.13.5 đã có thông báo rõ và tài liệu trong `src/tls.rs`, nên phần còn lại là phía thư viện bật feature (Laravel).
- Kết luận: **issue mới** ở laravel/rust-framework.

**Bản nháp (tiếng Anh):**

> **Title:** Depending on laravel-rust makes other reqwest clients in the same build panic (`rustls-no-provider`)
>
> **What happens**
>
> `laravel-rust-client` turns on reqwest's `rustls-no-provider` feature. Cargo unifies features, so every crate in the same build gets it. A crate that uses reqwest without TLS (`default-features = false`) now panics at `Client::new()`, because nothing installs a rustls provider outside a Laravel app.
>
> Laravel apps are fine, because `install_crypto_provider()` in `laravel-rust-core` installs aws-lc-rs at boot. The panic hits other binaries in the same workspace, like a load test tool or a test client.
>
> **Repro**
>
> Rust 1.100.1, laravel-rust 0.4.0, reqwest 0.13.5, Linux x86_64.
>
> `Cargo.toml`:
> ```toml
> [workspace]
> resolver = "3"
> members = ["app", "tool"]
> ```
>
> `app/Cargo.toml`:
> ```toml
> [dependencies]
> laravel-rust = { version = "=0.4.0", default-features = false }
> ```
>
> `tool/Cargo.toml`:
> ```toml
> [dependencies]
> reqwest = { version = "=0.13.5", default-features = false, features = ["json"] }
> ```
>
> `tool/src/main.rs`:
> ```rust
> fn main() {
>     let _client = reqwest::Client::new();
>     println!("tool: client built");
> }
> ```
>
> Run:
> ```
> cargo build --workspace
> ./target/debug/tool
> ```
>
> Result:
> ```
> thread 'main' panicked at .../reqwest-0.13.5/src/async_impl/client.rs:2501:5:
> No rustls crypto provider is configured. When using the `rustls-no-provider`
> feature you must install a crypto provider before building a Client. ...
> ```
>
> `cargo run -p tool` alone works and prints `tool: client built`, because reqwest then only has `json`.
>
> `cargo tree -e features -i reqwest` shows `rustls-no-provider` comes from `laravel-rust-client v0.4.0`, pulled in by `laravel-rust v0.4.0`.
>
> **Possible fix**
>
> In `laravel-rust-client`, use reqwest's `rustls` feature instead of `rustls-no-provider`. Laravel already turns on `rustls/aws_lc_rs`, so this adds very little. reqwest only uses its built-in provider when no default is installed, so Laravel's own `install_crypto_provider()` still works the same.
>
> I tested this with `[patch.crates-io]`: the same repro prints `tool: client built`. The only new feature in the build was `hyper-rustls/aws-lc-rs`.
>
> If you want to keep `rustls-no-provider`, a short note in the HTTP client docs would also help: other crates in your workspace that use reqwest must install a rustls provider first.
>
> I can open a PR for either option.

### Vấn đề 2: không có driver Cloudflare D1

**Đã thấy gì:**
- `README.md` (mục Copier) và `docs/adr/ADR-004-org-read-copier.md`: phải viết Worker riêng chỉ đọc D1 (`workers/organization-read-sync`, ký HMAC), lệnh `org-sync:watch` kéo 15 giây một lần vào Postgres.
- Tài liệu trong crate `laravel-rust-0.4.0/docs/database.md` dòng 39: "first-party support for PostgreSQL, MySQL, MariaDB, and SQLite". Chọn driver theo scheme URL `postgres://`, `mysql://`, `mariadb://`, `sqlite:`. Không có D1.

**Upstream:**
- Có issue gần: https://github.com/laravel/rust-framework/issues/708 "Support for wasm32 and Cloudflare Workers" (mở 3/12/2026, bản lưu 2026-12-03 3:32 chiều CST, trạng thái Backlog, chưa có trả lời của maintainer, chưa có PR). Bản demo của người mở dùng D1 trực tiếp qua workers-rs và ghi "sqlx không build được cho wasm32, nên model và query builder không dùng được trong Worker".
- Không thấy issue riêng cho driver D1 (tìm web 9:15 sáng CST). Issue mở sau 3/12: **chưa xác minh**.
- Kết luận: **comment ngắn** vào #708, không mở issue mới.

**Bản nháp comment (tiếng Anh):**

> Another use case for D1 here. I tried moving a Workers + D1 backend to Laravel for Rust step by step. Laravel supports Postgres, MySQL, MariaDB and SQLite, but not D1, so the new app could not read the old data.
>
> My workaround: a small read-only Worker that returns rows over signed HTTP, and a Laravel command that copies them into Postgres every 15 seconds. It works, but it is one more app to run and secure.
>
> If wasm32 support lands, a D1 driver through the workers-rs binding would remove this step. Would a D1 driver fit your plans, or should it live in a separate crate?

Lưu ý cho anh: câu "a Workers + D1 backend" cho người ngoài biết mình chạy trên Workers + D1 (không nêu tên sản phẩm). Nếu anh muốn kín hơn, bỏ câu đó.

### Vấn đề 3: script cài CLI bị chặn, CLI không có trên crates.io

**Đã thấy gì:**
- `docs/adr/ADR-003-p1-build-choices.md` mục 2: `laravel.com/install.sh` bị chặn (403), CLI không có trên crates.io, dùng `cargo run -p studio-api -- migrate` thay.
- Kiểm lại hôm nay (9:2x sáng CST): mã 403 đến từ **proxy của phiên làm việc này** ("this session's network settings don't allow this host"), không phải laravel.com từ chối. Vậy đây là mạng của mình, không phải lỗi Laravel.
- Trang cài đặt (https://laravel.com/rust/docs/0.x/installation.md, bản lưu 2026-12-19 4:46 sáng CST) chỉ có `install.sh` và `install.ps1`, không có cách cài tay, không nhắc cargo.
- Tài liệu `docs/development.md` trong crate đã có: "In environments where the laravel CLI isn't installed, run commands through Cargo instead: `cargo run -- route:list`". Vậy phần cargo đã có tài liệu, chỉ thiếu liên kết từ trang cài đặt.
- Laravel News (2/12/2026, bản lưu 2026-12-18 1:48 chiều CST) nói bản build sẵn nằm ở https://github.com/laravel/cli-releases/releases . Trang này trả 403 từ máy này, nội dung và checksum **chưa xác minh**.

**Upstream:**
- Có issue gần: https://github.com/laravel/rust/issues/101 "Windows install command flagged by Defender (Trojan) and uBlock (ClickFix)" (mở 1/12/2026, bản lưu 2026-12-02 8:49 tối CST, Backlog, chưa có trả lời maintainer). Người mở đã đề xuất cài tay từ cli-releases kèm SHA256 cho Windows.
- Không thấy issue riêng về `cargo install` hay crates.io (tìm web 9:15 sáng CST). Issue mở sau 3/12: **chưa xác minh**.
- Kết luận: **comment ngắn** vào #101 (thêm trường hợp Linux), không mở issue mới.

**Bản nháp comment (tiếng Anh):**

> Linux has a similar need. My network only allows some hosts, and laravel.com is not one of them, so `curl -fsSL https://laravel.com/install.sh | sh` fails with a 403 from my proxy. That is my network, not a Laravel bug.
>
> For an existing app, `cargo run -- migrate` and `cargo run` work fine, and development.md already says so. But the install page has no manual path, and `laravel new` needs the CLI.
>
> A short "Manual install" section would help on Windows and Linux: download from laravel/cli-releases, check the checksum, put `laravel` in `~/.laravel/bin`. A link to the `cargo run -- <command>` fallback would help too. I can send a docs PR if you want.

### Vấn đề 4: nhịp thay đổi phá API

**Đã thấy gì:** `laravel-rust-0.4.0/docs/upgrade.md`: v0.4.0 có 4 mục "Breaking API changes", v0.3.0 có 2, v0.2.0 có 1, tổng 7 (đếm tiêu đề `####`, hôm nay). Ngày 0.1.4 (1/12) và 0.4.0 (16/12) lấy từ ADR-003 (đọc crates.io 11:40 UTC hôm nay), em chưa đọc lại vì crates.io trả lỗi cho công cụ fetch.

**Upstream:** trang cài đặt đã cảnh báo "Releases before 1.0 may include breaking changes". `UPGRADE.md` ghi rõ mỗi bản minor trước 1.0 có thể đổi API. Không có gì sai để báo.

**Kết luận:** không soạn bản nháp (xem phần chấm điểm).

## 3. Chấm điểm: đăng bản nào trước

Tiêu chí và trọng số (khớp WHY: tăng ảnh hưởng bằng đóng góp có bằng chứng, ít công vì P3; nguồn mới được trọng số cao hơn):
- Giá trị cho maintainer (lỗi thật, nhiều người gặp): 30
- Khả năng được nhận (repro rõ, sửa nhỏ, không trùng): 25
- Độ phủ cho anh (mở đường PR, được maintainer biết tên): 25
- Công sức và rủi ro thấp cho anh: 10
- Độ mạnh và độ mới của bằng chứng (chạy lại hôm nay): 10

Điểm 0 đến 10 mỗi tiêu chí, tổng là trung bình có trọng số.

| Bản nháp | Giá trị 30 | Được nhận 25 | Độ phủ 25 | Công sức 10 | Bằng chứng 10 | Tổng |
|---|---|---|---|---|---|---|
| A. Issue mới: rustls-no-provider làm panic (vấn đề 1) | 8 | 8 | 9 | 9 | 10 | **8,55** |
| B. Comment #708: driver D1 (vấn đề 2) | 5 | 4 | 5 | 8 | 7 | 5,25 |
| C. Comment #101: cài CLI tay (vấn đề 3) | 4 | 5 | 3 | 9 | 5 | 4,60 |
| D. Nhịp phá API (vấn đề 4) | 2 | 1 | 2 | 7 | 9 | 2,95 |

**Chọn A, đăng trước.** WHY: lỗi thật, repro tối giản chạy lại được hôm nay, đã thử cách sửa 1 dòng và thấy chạy. Nếu maintainer đồng ý, PR theo sau chỉ là đổi 1 feature trong `laravel-rust-client`, nên đó có thể là PR đầu tiên được merge của anh ở repo này với công sức gần bằng 0. Không thấy issue trùng (trong phạm vi đã đọc).

**Loại hoặc để sau:**
- B (5,25): ca sử dụng hẹp, câu trả lời phụ thuộc #708 (wasm32) mà maintainer chưa phản hồi; driver D1 cho app chạy ngoài Worker phải đi qua HTTP API của Cloudflare, khó được nhận (suy luận). Để sau khi A có phản hồi, hoặc khi #708 có động tĩnh.
- C (4,60): 403 là do mạng của mình; #101 đã xin đúng điều này; comment kiểu "+1" ít giá trị. Chỉ nên đăng nếu anh muốn làm luôn PR tài liệu.
- D (2,95): beta đã cảnh báo trước, upgrade guide làm tốt; đăng sẽ giống phàn nàn (repo đã có vài issue tiêu cực như #103), có thể làm xấu hình ảnh của anh. Không soạn.

Bước kế tiếp đề xuất (cần anh nói "đăng"): đăng A ở https://github.com/laravel/rust-framework/issues . Trước khi bấm, tìm nhanh trong issue "rustls-no-provider" và "crypto provider" một lần nữa (phần em chưa xác minh được, xem dưới).

## 4. Chưa xác minh

- Danh sách issue của cả hai repo: em chỉ đọc được bản lưu ngày 2/12 và 3/12; trang tìm issue của GitHub bị robots chặn. Issue mở từ 3/12 đến nay có thể đã trùng: **chưa xác minh**.
- Nhánh chính của laravel/rust-framework có đổi feature reqwest sau 0.4.0 chưa: bản lưu `Cargo.toml` nhánh 0.x (2026-12-02 9:25 tối CST) còn là 0.1.5 và dùng rustls `ring`, khác crate 0.4.0 (`aws_lc_rs`). Trạng thái hôm nay: **chưa xác minh**.
- Bản mới nhất trên crates.io hôm nay: công cụ fetch lỗi. `docs/STATUS.md` ghi 0.4.0 là mới nhất lúc 9:08 sáng CST.
- Nội dung và checksum của https://github.com/laravel/cli-releases/releases : trả 403 từ máy này.
- Ngày phát hành 0.1.4 và 0.4.0: lấy từ ADR-003, em chưa đọc lại.
- Repro chỉ chạy trên Linux x86_64; macOS và Windows chưa thử.
- Câu "driver D1 cho app ngoài Worker phải đi qua HTTP API" và việc HTTP API có giới hạn tốc độ: suy luận, chưa đọc tài liệu Cloudflare hôm nay.
