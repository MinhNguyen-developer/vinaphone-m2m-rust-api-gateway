# Chú giải migrations/20260428121039_monthly_data_usage/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260428121039_monthly_data_usage` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260428121039_monthly_data_usage/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>CREATE TABLE "monthly_data_usage" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"msisdn" VARCHAR(15) NOT NULL,</code> | Cột `msisdn` (số thuê bao di động, giữ dạng chuỗi để bảo toàn số 0 đầu) dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"month" CHAR(7) NOT NULL,</code> | Cột `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) dùng kiểu PostgreSQL `CHAR` và cấm NULL. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"sms_noi_mang_used" INTEGER,</code> | Cột `sms_noi_mang_used` dùng kiểu PostgreSQL `INTEGER`. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"sms_ngoai_mang_used" INTEGER,</code> | Cột `sms_ngoai_mang_used` dùng kiểu PostgreSQL `INTEGER`. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"data_used_mb" INTEGER,</code> | Cột `data_used_mb` dùng kiểu PostgreSQL `INTEGER`. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"sms_quoc_te_used" INTEGER,</code> | Cột `sms_quoc_te_used` dùng kiểu PostgreSQL `INTEGER`. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"total_data" INTEGER,</code> | Cột `total_data` dùng kiểu PostgreSQL `INTEGER`. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"total_sms_noi_mang" INTEGER,</code> | Cột `total_sms_noi_mang` dùng kiểu PostgreSQL `INTEGER`. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"total_sms_ngoai_mang" INTEGER,</code> | Cột `total_sms_ngoai_mang` dùng kiểu PostgreSQL `INTEGER`. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"total_sms_quoc_te_used" INTEGER,</code> | Cột `total_sms_quoc_te_used` dùng kiểu PostgreSQL `INTEGER`. |
| 14 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "monthly_data_usage_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 16 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 17 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 18 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 19 | <code>CREATE UNIQUE INDEX "monthly_data_usage_msisdn_month_key" ON "monthly_data_usage"("msisdn", "month");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 20 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 21 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 22 | <code>ALTER TABLE "monthly_data_usage" ADD CONSTRAINT "monthly_data_usage_msisdn_fkey" FOREIGN KEY ("msisdn") REFERENCES "sims"("phone_number") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
