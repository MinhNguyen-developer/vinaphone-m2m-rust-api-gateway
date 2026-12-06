# Chú giải migrations/20260422165337_customer_model/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260422165337_customer_model` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260422165337_customer_model/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>CREATE TABLE "customers" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"customer_name" VARCHAR(255) NOT NULL,</code> | Cột `customer_name` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"customer_code" VARCHAR(100) NOT NULL,</code> | Cột `customer_code` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"synced_at" TIMESTAMP(3),</code> | Cột `synced_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 7 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "customers_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 9 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 10 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 11 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 12 | <code>CREATE UNIQUE INDEX "customers_customer_code_key" ON "customers"("customer_code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
