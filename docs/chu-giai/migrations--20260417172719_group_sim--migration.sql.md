# Chú giải migrations/20260417172719_group_sim/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260417172719_group_sim` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260417172719_group_sim/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sims" ADD COLUMN     "group_name" VARCHAR(255);</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 5 | <code>CREATE TABLE "GroupSim" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"group_id" INTEGER NOT NULL,</code> | Cột `group_id` dùng kiểu PostgreSQL `INTEGER` và cấm NULL. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"name" VARCHAR(100) NOT NULL,</code> | Cột `name` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"group_key" VARCHAR(50) NOT NULL,</code> | Cột `group_key` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 10 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "GroupSim_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 12 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 13 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 14 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 15 | <code>CREATE UNIQUE INDEX "GroupSim_group_id_key" ON "GroupSim"("group_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 16 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 17 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 18 | <code>CREATE UNIQUE INDEX "GroupSim_group_key_key" ON "GroupSim"("group_key");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
