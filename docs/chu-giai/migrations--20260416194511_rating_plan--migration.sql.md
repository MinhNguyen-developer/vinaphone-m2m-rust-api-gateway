# Chú giải migrations/20260416194511_rating_plan/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416194511_rating_plan` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260416194511_rating_plan/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sims" ADD COLUMN     "rating_plan_id" INTEGER,</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>ADD COLUMN     "rating_plan_name" VARCHAR(255);</code> | Bổ sung cột vào bảng hiện có. |
| 4 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 5 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 6 | <code>CREATE TABLE "rating_plans" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"rating_plan_id" VARCHAR(50) NOT NULL,</code> | Cột `rating_plan_id` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"code" VARCHAR(50) NOT NULL,</code> | Cột `code` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"name" VARCHAR(255) NOT NULL,</code> | Cột `name` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"synced_at" TIMESTAMP(3),</code> | Cột `synced_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 12 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "rating_plans_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 14 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 15 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 16 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 17 | <code>CREATE UNIQUE INDEX "rating_plans_code_key" ON "rating_plans"("code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
