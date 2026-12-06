# Chú giải migrations/20260523074010_add_sim_code_model/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260523074010_add_sim_code_model` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260523074010_add_sim_code_model/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sims" ADD COLUMN     "sim_code_id" UUID;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 5 | <code>CREATE TABLE "sim_codes" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"code" VARCHAR(50) NOT NULL,</code> | Cột `code` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 8 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "sim_codes_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 10 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 11 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 12 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 13 | <code>CREATE UNIQUE INDEX "sim_codes_code_key" ON "sim_codes"("code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 14 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 15 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 16 | <code>ALTER TABLE "sims" ADD CONSTRAINT "sims_sim_code_id_fkey" FOREIGN KEY ("sim_code_id") REFERENCES "sim_codes"("id") ON DELETE SET NULL ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
