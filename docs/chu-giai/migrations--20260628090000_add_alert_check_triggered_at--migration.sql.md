# Chú giải migrations/20260628090000_add_alert_check_triggered_at/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260628090000_add_alert_check_triggered_at` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260628090000_add_alert_check_triggered_at/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>ALTER TABLE "alert_checks"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 2 | <code>ADD COLUMN "triggered_at" TIMESTAMP(3);</code> | Bổ sung cột vào bảng hiện có. |
