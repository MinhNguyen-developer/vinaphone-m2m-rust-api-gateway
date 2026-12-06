# Chú giải migrations/20260412180604_initial_migration/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260412180604_initial_migration` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260412180604_initial_migration/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>CREATE TABLE "sims" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"phone_number" VARCHAR(15) NOT NULL,</code> | Cột `phone_number` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"imsi" VARCHAR(15),</code> | Cột `imsi` (mã nhận dạng thuê bao, giữ dạng chuỗi) dùng kiểu PostgreSQL `VARCHAR`. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"contract_code" VARCHAR(50),</code> | Cột `contract_code` dùng kiểu PostgreSQL `VARCHAR`. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"product_code" VARCHAR(50) NOT NULL,</code> | Cột `product_code` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"master_sim_code" VARCHAR(20),</code> | Cột `master_sim_code` dùng kiểu PostgreSQL `VARCHAR`. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"system_status" VARCHAR(20),</code> | Cột `system_status` dùng kiểu PostgreSQL `VARCHAR`. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"status" VARCHAR(30) NOT NULL DEFAULT 'Mới',</code> | Cột `status` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"used_mb" INTEGER NOT NULL DEFAULT 0,</code> | Cột `used_mb` (dung lượng sử dụng tính theo MB, có thể có phần lẻ) dùng kiểu PostgreSQL `INTEGER` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"first_used_at" TIMESTAMP(3),</code> | Cột `first_used_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"confirmed_at" TIMESTAMP(3),</code> | Cột `confirmed_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"created_at" DATE NOT NULL,</code> | Cột `created_at` dùng kiểu PostgreSQL `DATE` và cấm NULL. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"note" TEXT,</code> | Cột `note` dùng kiểu PostgreSQL `TEXT`. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"synced_at" TIMESTAMP(3),</code> | Cột `synced_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 17 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "sims_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 19 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 20 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 21 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 22 | <code>CREATE TABLE "usage_history" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"sim_id" UUID NOT NULL,</code> | Cột `sim_id` dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"month" CHAR(7) NOT NULL,</code> | Cột `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) dùng kiểu PostgreSQL `CHAR` và cấm NULL. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"used_mb" INTEGER NOT NULL DEFAULT 0,</code> | Cột `used_mb` (dung lượng sử dụng tính theo MB, có thể có phần lẻ) dùng kiểu PostgreSQL `INTEGER` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 27 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "usage_history_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 29 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 30 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 31 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 32 | <code>CREATE TABLE "master_sims" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"code" VARCHAR(20) NOT NULL,</code> | Cột `code` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"phone_number" VARCHAR(15) NOT NULL,</code> | Cột `phone_number` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"package_name" VARCHAR(100) NOT NULL,</code> | Cột `package_name` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"package_capacity_mb" INTEGER NOT NULL,</code> | Cột `package_capacity_mb` dùng kiểu PostgreSQL `INTEGER` và cấm NULL. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"used_mb" INTEGER NOT NULL DEFAULT 0,</code> | Cột `used_mb` (dung lượng sử dụng tính theo MB, có thể có phần lẻ) dùng kiểu PostgreSQL `INTEGER` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"description" TEXT,</code> | Cột `description` dùng kiểu PostgreSQL `TEXT`. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"synced_at" TIMESTAMP(3),</code> | Cột `synced_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 41 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "master_sims_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 43 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 44 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 45 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 46 | <code>CREATE TABLE "groups" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"name" VARCHAR(100) NOT NULL,</code> | Cột `name` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"description" TEXT,</code> | Cột `description` dùng kiểu PostgreSQL `TEXT`. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"created_at" DATE NOT NULL DEFAULT CURRENT_DATE,</code> | Cột `created_at` dùng kiểu PostgreSQL `DATE` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 51 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "groups_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 53 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 54 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 55 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 56 | <code>CREATE TABLE "sim_groups" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"sim_id" UUID NOT NULL,</code> | Cột `sim_id` dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"group_id" UUID NOT NULL,</code> | Cột `group_id` dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 59 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "sim_groups_pkey" PRIMARY KEY ("sim_id","group_id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 61 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 62 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 63 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 64 | <code>CREATE TABLE "alert_configs" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"label" VARCHAR(200) NOT NULL,</code> | Cột `label` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"threshold_mb" INTEGER NOT NULL,</code> | Cột `threshold_mb` dùng kiểu PostgreSQL `INTEGER` và cấm NULL. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"sim_id" UUID,</code> | Cột `sim_id` dùng kiểu PostgreSQL `UUID`. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"group_id" UUID,</code> | Cột `group_id` dùng kiểu PostgreSQL `UUID`. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"product_code" VARCHAR(50),</code> | Cột `product_code` dùng kiểu PostgreSQL `VARCHAR`. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"active" BOOLEAN NOT NULL DEFAULT true,</code> | Cột `active` dùng kiểu PostgreSQL `BOOLEAN` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"created_at" TIMESTAMP(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `created_at` dùng kiểu PostgreSQL `TIMESTAMP` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 73 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "alert_configs_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 75 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 76 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 77 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 78 | <code>CREATE TABLE "alert_checks" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"sim_id" UUID NOT NULL,</code> | Cột `sim_id` dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"alert_id" UUID NOT NULL,</code> | Cột `alert_id` dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"checked" BOOLEAN NOT NULL DEFAULT false,</code> | Cột `checked` dùng kiểu PostgreSQL `BOOLEAN` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"checked_at" TIMESTAMP(3),</code> | Cột `checked_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"checked_by" VARCHAR(100),</code> | Cột `checked_by` dùng kiểu PostgreSQL `VARCHAR`. |
| 85 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "alert_checks_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 87 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 88 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 89 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 90 | <code>CREATE UNIQUE INDEX "sims_phone_number_key" ON "sims"("phone_number");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 91 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 92 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 93 | <code>CREATE UNIQUE INDEX "sims_imsi_key" ON "sims"("imsi");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 94 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 95 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 96 | <code>CREATE UNIQUE INDEX "usage_history_sim_id_month_key" ON "usage_history"("sim_id", "month");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 97 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 98 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 99 | <code>CREATE UNIQUE INDEX "master_sims_code_key" ON "master_sims"("code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 100 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 101 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 102 | <code>CREATE UNIQUE INDEX "master_sims_phone_number_key" ON "master_sims"("phone_number");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 103 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 104 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 105 | <code>CREATE UNIQUE INDEX "alert_checks_sim_id_alert_id_key" ON "alert_checks"("sim_id", "alert_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 106 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 107 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 108 | <code>ALTER TABLE "usage_history" ADD CONSTRAINT "usage_history_sim_id_fkey" FOREIGN KEY ("sim_id") REFERENCES "sims"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 109 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 110 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 111 | <code>ALTER TABLE "sim_groups" ADD CONSTRAINT "sim_groups_sim_id_fkey" FOREIGN KEY ("sim_id") REFERENCES "sims"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 112 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 113 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 114 | <code>ALTER TABLE "sim_groups" ADD CONSTRAINT "sim_groups_group_id_fkey" FOREIGN KEY ("group_id") REFERENCES "groups"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 115 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 116 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 117 | <code>ALTER TABLE "alert_configs" ADD CONSTRAINT "alert_configs_sim_id_fkey" FOREIGN KEY ("sim_id") REFERENCES "sims"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 118 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 119 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 120 | <code>ALTER TABLE "alert_configs" ADD CONSTRAINT "alert_configs_group_id_fkey" FOREIGN KEY ("group_id") REFERENCES "groups"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 121 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 122 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 123 | <code>ALTER TABLE "alert_checks" ADD CONSTRAINT "alert_checks_sim_id_fkey" FOREIGN KEY ("sim_id") REFERENCES "sims"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 124 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 125 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 126 | <code>ALTER TABLE "alert_checks" ADD CONSTRAINT "alert_checks_alert_id_fkey" FOREIGN KEY ("alert_id") REFERENCES "alert_configs"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
