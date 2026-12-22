# Trạng thái hiện tại và target

WHY: anh hỏi 19/12 "Có bảng nào về trạng thái hiện tại và target chưa". Bảng này gộp một chỗ: đã làm được gì, đích là gì, còn thiếu bao nhiêu. Số đo và số đếm lấy ngày 2026-12-19, khoảng 9:00 sáng CST. Cập nhật file này mỗi lần một lát cắt mới chạy trên bản mới. Checklist và timeline chi tiết theo cấp: docs/roadmap/.

Cập nhật 22/12/2026, khoảng 8:00 sáng CST: nhóm đọc chỉ dùng bảng org và member đã chạy trên bản mới trên máy (W1-a cây org, W1-c slug, locale, management-permissions, list org); W1-b sửa lỗi 400 của member. Đo lại hành vi Worker cũ cùng ngày.

Sửa ngày 19/12, 9:28 sáng CST: bản đầu ghi 696 operation vì cộng trùng spec admin và internal; đếm theo cặp method và path thì là 597.

Target gốc (lời anh ngày 1/12): "viết lại toàn bộ AI Kit Studio bằng Laravel rust nhé, optimize project tối da và cache hit".

| Hạng mục | Hiện tại | Target | Còn thiếu |
|---|---|---|---|
| Phạm vi viết lại | 11 operation chạy trên bản mới trên máy (list member, get member, ancestors, children, descendants, tree, check-slug, org theo slug, locale-defaults, management-permissions, list org) | Toàn bộ AI Kit Studio: 597 operation khác nhau (237 đọc, 360 ghi), đếm từ openapi của lumilink-be 7732475. Spec admin và internal trùng với spec public | 586 operation, khoảng 1,8% đã xong |
| Module organization | 11/69 operation trên bản mới. GET org vẫn ở bản cũ vì handler cũ còn ghi recent org. PUT role và DELETE member mới có spec và test | 69/69 operation | 58 operation (19 đọc của W1, 39 ghi). Việc ghi chờ cổng P2 (ADR-001) |
| 21 nhóm module còn lại | Chưa bắt đầu (agent-management, connectors, coding-mode, work-item, billing, ...). 5 module khác không có operation HTTP | Mỗi module có contract test xanh cả hai bên rồi mới chuyển | Cả 21 nhóm, thứ tự ở docs/roadmap/L2-module |
| Dữ liệu | D1 là nơi ghi duy nhất. Postgres là bản chép chỉ đọc, bộ chép chạy và kiểm trên máy | P2: Postgres làm chủ sau cổng đo được, thu quyền deny-first | Cổng P2, deny-first, chuyển các handler ghi |
| Giống bản cũ | 42/42 ca test xanh trên cả bản cũ và bản mới, 3 lần (14 member, 4 lỗi 400 của member, 10 cây org, 4 slug, 3 locale, 2 management-permissions, 5 list org). List org: 5894/6078 câu trả lời giống hệt trên 1013 user; management-permissions và locale-defaults: 5734/5892 trên 1318 org; phần còn lại chỉ khác chữ lỗi V8, 0 khác biệt khác (22/12). Múi giờ: 1813/1813 tên cho cùng kết quả. Member chạy lại 22/12: 1404/1404 giống hệt trên 234 org. Member: 372/372 câu trả lời giống hệt trên 62 org (19/12). Cây org: 1992/2072 giống hệt từng byte trên 235 org; 80 ca còn lại cùng status và mã lỗi, chỉ khác đoạn chữ lỗi JSON.parse của V8 (22/12) | Mọi operation chuyển sang đều có contract test xanh cả hai bên | Viết test cho từng operation mới |
| Hiệu năng (Postgres trên máy) | List member: p95 1,73 ms ở 50 req/s, 1,10 ms ở 200 req/s. Tree 21 org: p95 3,17 ms ở 50 req/s, 1,95 ms ở 200 req/s, 0 lỗi. RAM 22,6 MB lúc rảnh, cao nhất 25,3 MB | Cổng P0 trong kế hoạch: p95 dưới 100 ms trên máy. Tham khảo: Laravel tự đo RAM 16 MB | Đạt cổng trên máy. Chưa có số trên cloud |
| Cache (anh yêu cầu "cache hit") | Chưa có cache trong app. ADR-003 hoãn (8,55 so với làm ngay 6,35) vì chưa có tải thật để đo | Cache có số đo hit rate trên tải thật | Cần tải thật hoặc bản ghi tải từ prod trước |
| Build | Build lạnh bản release 141 giây trên 4 core. Agent sửa lỗi compile 4 vòng cho P1 | Chưa đặt target. Tham khảo: Laravel tự đo build lạnh trên Cloud 3 phút 1 giây | Đặt target khi có CI chạy tay |
| Deploy | Không có gì chạy ngoài máy. Repo đã public ngày 19/12 (AIKitLLC/aikit-studio-rust), không workflow | Kế hoạch 1/12: Laravel Cloud hoặc Cloudflare Containers, chọn theo số đo | Tạm dừng cloud theo lời anh 19/12; sau đó anh đổi quyết định cho repo public và thử Rattle (ADR-005) |
| Chi phí | $0. Bộ chép đọc D1 prod thêm $0 (khoảng 39 triệu dòng mỗi tháng, trong 25 tỉ gồm sẵn) | Khi lên cloud: khoảng $24 mỗi tháng nếu dùng Laravel Cloud Starter (ước tính, ADR-004) | Chưa phát sinh |
| Framework | laravel-rust 0.4.0, bản mới nhất trên crates.io (đọc 9:08 sáng CST). 7 thay đổi phá API trong 2 tuần, nên framework chỉ nằm trong apps/studio-api | 1.0 stable. Laravel hẹn 6 đến 8 tuần sau 1/12, tức khoảng 12/1 đến 26/1/2027 (em tự tính) | Nâng cấp khi stable ra |
| Port Audit (phần mềm làm trước trong kế hoạch 1/12) | Chưa làm | Kế hoạch cũ: bản v0 trong 14/12 đến 31/12, bán qua phễu Audit A từ 4/1/2027 | Mốc v0 đã trễ. Cần anh chốt còn giữ hướng này không |

Nguồn: ADR-001, ADR-003, ADR-004, docs/p1-measurements.md, docs/contracts/organization/v1.0-p1/operations.json, openapi trong lumilink-be 7732475, https://crates.io/crates/laravel-rust, kế hoạch Claude Doc "Kế hoạch Laravel Rust cho AI Kit" (1/12).
