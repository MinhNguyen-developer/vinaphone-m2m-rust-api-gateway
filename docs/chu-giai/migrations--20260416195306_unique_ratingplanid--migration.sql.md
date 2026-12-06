# Chú giải migrations/20260416195306_unique_ratingplanid/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416195306_unique_ratingplanid` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260416195306_unique_ratingplanid/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>/*</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 2 | <code>&nbsp;&nbsp;Warnings:</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>&nbsp;&nbsp;- A unique constraint covering the columns &#96;[rating_plan_id]&#96; on the table &#96;rating_plans&#96; will be added. If there are existing duplicate values, this will fail.</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 5 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 6 | <code>*/</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 7 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 8 | <code>CREATE UNIQUE INDEX "rating_plans_rating_plan_id_key" ON "rating_plans"("rating_plan_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
