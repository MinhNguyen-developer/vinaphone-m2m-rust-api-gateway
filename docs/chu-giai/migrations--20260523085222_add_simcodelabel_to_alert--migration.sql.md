# Chú giải migrations/20260523085222_add_simcodelabel_to_alert/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260523085222_add_simcodelabel_to_alert` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260523085222_add_simcodelabel_to_alert/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "alert_configs" ADD COLUMN     "sim_code_label" VARCHAR(50);</code> | Đổi cấu trúc của bảng đã tồn tại. |
