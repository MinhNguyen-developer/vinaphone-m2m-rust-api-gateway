# Chú giải migrations/20261021130000_contract_account_data_isolation/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021130000_contract_account_data_isolation` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261021130000_contract_account_data_isolation/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Run only after tenant-aware API code is live and all old API instances are stopped.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>-- The statements are safe to retry if the migration runner is interrupted.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>ALTER TABLE "sims" DROP CONSTRAINT IF EXISTS "sims_rating_plan_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 5 | <code>ALTER TABLE "sims" DROP CONSTRAINT IF EXISTS "sims_sim_code_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 6 | <code>ALTER TABLE "usage_history" DROP CONSTRAINT IF EXISTS "usage_history_sim_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 7 | <code>ALTER TABLE "sim_groups" DROP CONSTRAINT IF EXISTS "sim_groups_sim_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 8 | <code>ALTER TABLE "sim_groups" DROP CONSTRAINT IF EXISTS "sim_groups_group_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 9 | <code>ALTER TABLE "alert_configs" DROP CONSTRAINT IF EXISTS "alert_configs_sim_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 10 | <code>ALTER TABLE "alert_configs" DROP CONSTRAINT IF EXISTS "alert_configs_group_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 11 | <code>ALTER TABLE "alert_checks" DROP CONSTRAINT IF EXISTS "alert_checks_sim_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 12 | <code>ALTER TABLE "alert_checks" DROP CONSTRAINT IF EXISTS "alert_checks_alert_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 13 | <code>ALTER TABLE "contracts" DROP CONSTRAINT IF EXISTS "contracts_customer_code_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 14 | <code>ALTER TABLE "monthly_data_usage" DROP CONSTRAINT IF EXISTS "monthly_data_usage_msisdn_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 15 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 16 | <code>DROP INDEX IF EXISTS "sims_phone_number_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 17 | <code>DROP INDEX IF EXISTS "sims_imsi_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 18 | <code>DROP INDEX IF EXISTS "usage_history_sim_id_month_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 19 | <code>DROP INDEX IF EXISTS "sim_codes_code_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 20 | <code>DROP INDEX IF EXISTS "master_sims_code_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 21 | <code>DROP INDEX IF EXISTS "master_sims_phone_number_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 22 | <code>DROP INDEX IF EXISTS "GroupSim_group_id_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 23 | <code>DROP INDEX IF EXISTS "GroupSim_group_key_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 24 | <code>DROP INDEX IF EXISTS "alert_checks_sim_id_alert_id_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 25 | <code>DROP INDEX IF EXISTS "sim_group_members_group_id_msisdn_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 26 | <code>DROP INDEX IF EXISTS "rating_plans_rating_plan_id_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 27 | <code>DROP INDEX IF EXISTS "rating_plans_code_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 28 | <code>DROP INDEX IF EXISTS "customers_customer_code_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 29 | <code>DROP INDEX IF EXISTS "contracts_contract_id_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 30 | <code>DROP INDEX IF EXISTS "contracts_contract_code_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 31 | <code>DROP INDEX IF EXISTS "monthly_data_usage_msisdn_month_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
| 32 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 33 | <code>ALTER TABLE "sim_groups" DROP CONSTRAINT IF EXISTS "sim_groups_pkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 34 | <code>ALTER TABLE "sim_groups"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 35 | <code>&nbsp;&nbsp;ADD CONSTRAINT "sim_groups_pkey"</code> | Đặt ràng buộc để database kiểm cả các tiến trình ghi khác. |
| 36 | <code>&nbsp;&nbsp;PRIMARY KEY ("account_id", "sim_id", "group_id");</code> | Chỉ định khóa chính để định danh một hàng. |
| 37 | <code>DROP INDEX IF EXISTS "sim_groups_account_id_sim_id_group_id_key";</code> | Gỡ index cũ để chuyển sang tập cột khóa khác. |
