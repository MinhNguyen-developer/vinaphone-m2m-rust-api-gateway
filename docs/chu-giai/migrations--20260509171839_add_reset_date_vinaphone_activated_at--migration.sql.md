# Chú giải migrations/20260509171839_add_reset_date_vinaphone_activated_at/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260509171839_add_reset_date_vinaphone_activated_at` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260509171839_add_reset_date_vinaphone_activated_at/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sims" ADD COLUMN     "reset_date" TIMESTAMP(3),</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>ADD COLUMN     "vinaphone_activated_at" TIMESTAMP(3);</code> | Bổ sung cột vào bảng hiện có. |
