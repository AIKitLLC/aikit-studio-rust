# L1 · Hướng 2: Port Audit

[↑ L1: ba hướng](README.md) · [↑ L0](../L0-tong-quan/README.md) · [Bản mẫu chi tiết](port-audit-v0.md)

## WHY
Kế hoạch 1/12 chấm Port Audit 84/100: khách Laravel PHP muốn biết chuyển sang Laravel for Rust có đáng không, và bán được trước bản stable qua phễu Audit A $199 đang có. Rủi ro: Audit A đã gửi 10/12 mail mà chưa có lead (số ngày 1/12), nên nhu cầu chưa chứng minh.

## Số đo để chấm (05/01/2027)
- Giờ công để quét một app PHP và điền bản mẫu.
- Tỉ lệ route, model, job, package ánh xạ được sang Rust.
- Tốc độ một endpoint trước (php-fpm) và sau (Rust), cùng máy.
- Lead, chỉ khi anh cho đăng trang hoặc gửi mail.

## Checklist và timeline
### Bước 0 · 19/12/2026 · xong
- [x] Bản mẫu báo cáo v0 và một ví dụ đã điền từ W0 ([port-audit-v0.md](port-audit-v0.md))
- [x] Chấm bước tiếp: quét app PHP công khai 7,60; landing page nháp 6,10; chờ stable 4,40

### Bước A · 22/12 đến 24/12/2026 (ước tính)
- [ ] Cài PHP 8.3 trở lên và php-fpm trên máy làm việc, từ registry chính thức
- [ ] Clone BookStack hoặc koel (MIT) vào thư mục tạm, chỉ đọc
- [ ] Điền bảng ánh xạ route, model, job, package
- [ ] Port một endpoint đọc, đo trước và sau trên cùng máy
- [ ] Ghi giờ công thật để hiệu chỉnh cách ước tính công sức

### Bước B · sau A · cần anh duyệt khi đăng
- [ ] Nháp landing page và mail Audit A, dùng báo cáo mẫu PHP thật
- [ ] Anh duyệt rồi mới đăng hoặc gửi

### Chưa xác minh
- Nhu cầu thật, số cloud, các package Sanctum, Passport, Horizon, Livewire bên Rust (xem mục 4 của bản mẫu).
