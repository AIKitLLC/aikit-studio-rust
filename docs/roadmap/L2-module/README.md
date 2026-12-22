# L2 · Module

[↑ L1: hướng chi phí và tốc độ](../L1-huong/1-chi-phi-toc-do.md) · [↓ L3: từng operation](../L3-operation/README.md) · [↑ L0](../L0-tong-quan/README.md)

WHY: chia việc viết lại theo module của bản cũ, thứ tự theo điểm có trọng số, để mỗi đợt (wave) ra một bằng chứng đo được.

Đếm từ lumilink-be `7732475`: 597 operation, bản mới chạy 11. Sinh bởi `tools/roadmap/gen.py`, đừng sửa tay; đổi điểm trong `docs/roadmap/plan.json` rồi chạy lại.

| Wave | Module | Điểm | Đọc | Ghi | Đã chạy | Khung thời gian |
|---|---|---|---|---|---|---|
| W1 | [organization](organization.md) | 77 | 30 | 39 | 11 | 22/12/2026 đến 02/01/2027 (ước tính) |
| W2 | [system-workflow](system-workflow.md) | 74 | 1 | 1 | 0 | 04/01 đến 22/01/2027 (ước tính) |
| W2 | [usage](usage.md) | 74 | 3 | 2 | 0 | 04/01 đến 22/01/2027 (ước tính) |
| W2 | [work-item](work-item.md) | 73 | 6 | 8 | 0 | 04/01 đến 22/01/2027 (ước tính) |
| W2 | [agent-management](agent-management.md) | 70 | 12 | 23 | 0 | 04/01 đến 22/01/2027 (ước tính) |
| W2 | [project](project.md) | 68 | 10 | 22 | 0 | 04/01 đến 22/01/2027 (ước tính) |
| W3 | [model-gateway](model-gateway.md) | 73 | 3 | 6 | 0 | 25/01 đến 12/02/2027 (ước tính) |
| W3 | [schedule-management](schedule-management.md) | 60 | 4 | 5 | 0 | 25/01 đến 12/02/2027 (ước tính) |
| W3 | [onboarding](onboarding.md) | 55 | 2 | 4 | 0 | 25/01 đến 12/02/2027 (ước tính) |
| W3 | [fleet](fleet.md) | 54 | 5 | 8 | 0 | 25/01 đến 12/02/2027 (ước tính) |
| W3 | [knowledge](knowledge.md) | 54 | 8 | 12 | 0 | 25/01 đến 12/02/2027 (ước tính) |
| W3 | [templates](templates.md) | 54 | 3 | 10 | 0 | 25/01 đến 12/02/2027 (ước tính) |
| W3 | [user-settings](user-settings.md) | 52 | 1 | 3 | 0 | 25/01 đến 12/02/2027 (ước tính) |
| W4 | [identity](identity.md) | 71 | 1 | 5 | 0 | sau cổng bảo mật, chưa đặt ngày |
| W4 | [ai-conversation-engine](ai-conversation-engine.md) | 61 | 27 | 35 | 0 | sau cổng bảo mật, chưa đặt ngày |
| W4 | [billing](billing.md) | 57 | 3 | 3 | 0 | sau cổng bảo mật, chưa đặt ngày |
| W4 | [coding-mode](coding-mode.md) | 53 | 7 | 14 | 0 | sau cổng bảo mật, chưa đặt ngày |
| W4 | [app-api-keys](app-api-keys.md) | 46 | 4 | 5 | 0 | sau cổng bảo mật, chưa đặt ngày |
| W5 | [ops](ops.md) | 45 | 23 | 17 | 0 | sau W4, chưa đặt ngày |
| W5 | [public-apps](public-apps.md) | 45 | 32 | 41 | 0 | sau W4, chưa đặt ngày |
| W5 | [connectors](connectors.md) | 36 | 45 | 75 | 0 | sau W4, chưa đặt ngày |
| W5 | [admin](admin.md) | 31 | 7 | 22 | 0 | sau W4, chưa đặt ngày |

Tiêu chí điểm: D = Module khác phụ thuộc vào nó (30); P = Khớp ưu tiên của anh (cache hit, dogfood, bảo mật) (25); R = Tỉ lệ đọc cao (đọc chuyển được ngay ở P1) (15); S = Nhỏ, ra bằng chứng nhanh (15); K = Rủi ro thấp (không giữ khoá, không trả tiền, không đăng nhập) (15).
Module không có operation HTTP trong spec: audit, feedback, shared, studio-app-generator, studio-customer.
