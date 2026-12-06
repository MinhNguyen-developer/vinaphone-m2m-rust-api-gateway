# Chú giải migrations/20260531160004_alert_config_status/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260531160004_alert_config_status` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260531160004_alert_config_status/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>/*</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 2 | <code>&nbsp;&nbsp;Warnings:</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>&nbsp;&nbsp;- You are about to drop the column &#96;active&#96; on the &#96;alert_configs&#96; table. All the data in the column will be lost.</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 5 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 6 | <code>*/</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 7 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 8 | <code>ALTER TABLE "alert_configs" DROP COLUMN "active",</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 9 | <code>ADD COLUMN     "status" INTEGER NOT NULL DEFAULT 1;</code> | Bổ sung cột vào bảng hiện có. |
