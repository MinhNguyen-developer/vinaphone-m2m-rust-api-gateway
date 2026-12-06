# Chú giải migrations/20260416085322_add_sog_fields_and_group_members/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416085322_add_sog_fields_and_group_members` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260416085322_add_sog_fields_and_group_members/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sims" ADD COLUMN     "sog_group_id" VARCHAR(50),</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>ADD COLUMN     "sog_group_name" VARCHAR(255),</code> | Bổ sung cột vào bảng hiện có. |
| 4 | <code>ADD COLUMN     "sog_is_owner" BOOLEAN,</code> | Bổ sung cột vào bảng hiện có. |
| 5 | <code>ADD COLUMN     "sog_ma_goi" VARCHAR(100);</code> | Bổ sung cột vào bảng hiện có. |
| 6 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 7 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 8 | <code>CREATE TABLE "sim_group_members" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"group_id" VARCHAR(50) NOT NULL,</code> | Cột `group_id` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"msisdn" VARCHAR(15) NOT NULL,</code> | Cột `msisdn` (số thuê bao di động, giữ dạng chuỗi để bảo toàn số 0 đầu) dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"rating_plan_name" VARCHAR(255),</code> | Cột `rating_plan_name` dùng kiểu PostgreSQL `VARCHAR`. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"status" INTEGER,</code> | Cột `status` dùng kiểu PostgreSQL `INTEGER`. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"synced_at" TIMESTAMP(3),</code> | Cột `synced_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 15 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "sim_group_members_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 17 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 18 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 19 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 20 | <code>CREATE UNIQUE INDEX "sim_group_members_group_id_msisdn_key" ON "sim_group_members"("group_id", "msisdn");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
