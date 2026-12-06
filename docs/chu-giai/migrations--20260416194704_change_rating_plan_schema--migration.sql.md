# Chú giải migrations/20260416194704_change_rating_plan_schema/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416194704_change_rating_plan_schema` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260416194704_change_rating_plan_schema/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>/*</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 2 | <code>&nbsp;&nbsp;Warnings:</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>&nbsp;&nbsp;- Changed the type of &#96;rating_plan_id&#96; on the &#96;rating_plans&#96; table. No cast exists, the column would be dropped and recreated, which cannot be done if there is data, since the column is required.</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 5 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 6 | <code>*/</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 7 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 8 | <code>ALTER TABLE "rating_plans" DROP COLUMN "rating_plan_id",</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 9 | <code>ADD COLUMN     "rating_plan_id" INTEGER NOT NULL;</code> | Bổ sung cột vào bảng hiện có. |
