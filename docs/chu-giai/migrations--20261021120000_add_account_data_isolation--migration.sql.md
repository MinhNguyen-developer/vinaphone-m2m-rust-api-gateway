# Chú giải migrations/20261021120000_add_account_data_isolation/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021120000_add_account_data_isolation` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261021120000_add_account_data_isolation/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Existing rows are assigned to the reserved legacy account by the column default.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 3 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 4 | <code>ALTER TABLE "sims" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 5 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 6 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 7 | <code>ALTER TABLE "usage_history" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 8 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 9 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 10 | <code>ALTER TABLE "sim_codes" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 11 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 12 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 13 | <code>ALTER TABLE "master_sims" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 14 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 15 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 16 | <code>ALTER TABLE "groups" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 17 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 18 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 19 | <code>ALTER TABLE "GroupSim" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 20 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 21 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 22 | <code>ALTER TABLE "sim_groups"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 23 | <code>ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Bổ sung cột vào bảng hiện có. |
| 24 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 25 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 26 | <code>ALTER TABLE "alert_configs" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 27 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 28 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 29 | <code>ALTER TABLE "alert_checks" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 30 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 31 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 32 | <code>ALTER TABLE "sim_group_members" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 33 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 34 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 35 | <code>ALTER TABLE "rating_plans" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 36 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 37 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 38 | <code>ALTER TABLE "customers" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 39 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 40 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 41 | <code>ALTER TABLE "contracts" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 42 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 43 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 44 | <code>ALTER TABLE "monthly_data_usage" ADD COLUMN "account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 45 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 46 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 47 | <code>CREATE UNIQUE INDEX "sims_account_id_id_key" ON "sims"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 48 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 49 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 50 | <code>CREATE UNIQUE INDEX "sims_account_id_phone_number_key" ON "sims"("account_id", "phone_number");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 51 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 52 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 53 | <code>CREATE UNIQUE INDEX "sims_account_id_imsi_key" ON "sims"("account_id", "imsi");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 54 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 55 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 56 | <code>CREATE UNIQUE INDEX "usage_history_account_id_sim_id_month_key" ON "usage_history"("account_id", "sim_id", "month");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 57 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 58 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 59 | <code>CREATE UNIQUE INDEX "sim_codes_account_id_id_key" ON "sim_codes"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 60 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 61 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 62 | <code>CREATE UNIQUE INDEX "sim_codes_account_id_code_key" ON "sim_codes"("account_id", "code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 63 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 64 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 65 | <code>CREATE UNIQUE INDEX "master_sims_account_id_code_key" ON "master_sims"("account_id", "code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 66 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 67 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 68 | <code>CREATE UNIQUE INDEX "master_sims_account_id_phone_number_key" ON "master_sims"("account_id", "phone_number");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 69 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 70 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 71 | <code>CREATE UNIQUE INDEX "groups_account_id_id_key" ON "groups"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 72 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 73 | <code>-- Keep the legacy primary key through the expand phase for old application instances.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 74 | <code>CREATE UNIQUE INDEX "sim_groups_account_id_sim_id_group_id_key" ON "sim_groups"("account_id", "sim_id", "group_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 75 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 76 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 77 | <code>CREATE UNIQUE INDEX "GroupSim_account_id_group_id_key" ON "GroupSim"("account_id", "group_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 78 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 79 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 80 | <code>CREATE UNIQUE INDEX "GroupSim_account_id_group_key_key" ON "GroupSim"("account_id", "group_key");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 81 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 82 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 83 | <code>CREATE UNIQUE INDEX "alert_configs_account_id_id_key" ON "alert_configs"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 84 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 85 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 86 | <code>CREATE UNIQUE INDEX "alert_checks_account_id_id_key" ON "alert_checks"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 87 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 88 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 89 | <code>CREATE UNIQUE INDEX "alert_checks_account_id_sim_id_alert_id_key" ON "alert_checks"("account_id", "sim_id", "alert_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 90 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 91 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 92 | <code>CREATE UNIQUE INDEX "sim_group_members_account_id_group_id_msisdn_key" ON "sim_group_members"("account_id", "group_id", "msisdn");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 93 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 94 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 95 | <code>CREATE UNIQUE INDEX "rating_plans_account_id_id_key" ON "rating_plans"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 96 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 97 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 98 | <code>CREATE UNIQUE INDEX "rating_plans_account_id_rating_plan_id_key" ON "rating_plans"("account_id", "rating_plan_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 99 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 100 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 101 | <code>CREATE UNIQUE INDEX "rating_plans_account_id_code_key" ON "rating_plans"("account_id", "code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 102 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 103 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 104 | <code>CREATE UNIQUE INDEX "customers_account_id_id_key" ON "customers"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 105 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 106 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 107 | <code>CREATE UNIQUE INDEX "customers_account_id_customer_code_key" ON "customers"("account_id", "customer_code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 108 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 109 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 110 | <code>CREATE UNIQUE INDEX "contracts_account_id_id_key" ON "contracts"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 111 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 112 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 113 | <code>CREATE UNIQUE INDEX "contracts_account_id_contract_id_key" ON "contracts"("account_id", "contract_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 114 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 115 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 116 | <code>CREATE UNIQUE INDEX "contracts_account_id_contract_code_key" ON "contracts"("account_id", "contract_code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 117 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 118 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 119 | <code>CREATE UNIQUE INDEX "monthly_data_usage_account_id_msisdn_month_key" ON "monthly_data_usage"("account_id", "msisdn", "month");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 120 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 121 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 122 | <code>ALTER TABLE "sims" ADD CONSTRAINT "sims_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 123 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 124 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 125 | <code>ALTER TABLE "sims" ADD CONSTRAINT "sims_account_id_rating_plan_id_fkey" FOREIGN KEY ("account_id", "rating_plan_id") REFERENCES "rating_plans"("account_id", "rating_plan_id") ON DELETE RESTRICT ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 126 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 127 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 128 | <code>ALTER TABLE "sims" ADD CONSTRAINT "sims_account_id_sim_code_id_fkey" FOREIGN KEY ("account_id", "sim_code_id") REFERENCES "sim_codes"("account_id", "code") ON DELETE RESTRICT ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 129 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 130 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 131 | <code>ALTER TABLE "usage_history" ADD CONSTRAINT "usage_history_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 132 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 133 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 134 | <code>ALTER TABLE "usage_history" ADD CONSTRAINT "usage_history_account_id_sim_id_fkey" FOREIGN KEY ("account_id", "sim_id") REFERENCES "sims"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 135 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 136 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 137 | <code>ALTER TABLE "sim_codes" ADD CONSTRAINT "sim_codes_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 138 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 139 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 140 | <code>ALTER TABLE "master_sims" ADD CONSTRAINT "master_sims_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 141 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 142 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 143 | <code>ALTER TABLE "groups" ADD CONSTRAINT "groups_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 144 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 145 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 146 | <code>ALTER TABLE "GroupSim" ADD CONSTRAINT "GroupSim_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 147 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 148 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 149 | <code>ALTER TABLE "sim_groups" ADD CONSTRAINT "sim_groups_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 150 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 151 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 152 | <code>ALTER TABLE "sim_groups" ADD CONSTRAINT "sim_groups_account_id_sim_id_fkey" FOREIGN KEY ("account_id", "sim_id") REFERENCES "sims"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 153 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 154 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 155 | <code>ALTER TABLE "sim_groups" ADD CONSTRAINT "sim_groups_account_id_group_id_fkey" FOREIGN KEY ("account_id", "group_id") REFERENCES "groups"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 156 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 157 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 158 | <code>ALTER TABLE "alert_configs" ADD CONSTRAINT "alert_configs_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 159 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 160 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 161 | <code>ALTER TABLE "alert_configs" ADD CONSTRAINT "alert_configs_account_id_sim_id_fkey" FOREIGN KEY ("account_id", "sim_id") REFERENCES "sims"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 162 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 163 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 164 | <code>ALTER TABLE "alert_configs" ADD CONSTRAINT "alert_configs_account_id_group_id_fkey" FOREIGN KEY ("account_id", "group_id") REFERENCES "groups"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 165 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 166 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 167 | <code>ALTER TABLE "alert_checks" ADD CONSTRAINT "alert_checks_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 168 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 169 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 170 | <code>ALTER TABLE "alert_checks" ADD CONSTRAINT "alert_checks_account_id_sim_id_fkey" FOREIGN KEY ("account_id", "sim_id") REFERENCES "sims"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 171 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 172 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 173 | <code>ALTER TABLE "alert_checks" ADD CONSTRAINT "alert_checks_account_id_alert_id_fkey" FOREIGN KEY ("account_id", "alert_id") REFERENCES "alert_configs"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 174 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 175 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 176 | <code>ALTER TABLE "sim_group_members" ADD CONSTRAINT "sim_group_members_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 177 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 178 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 179 | <code>ALTER TABLE "rating_plans" ADD CONSTRAINT "rating_plans_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 180 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 181 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 182 | <code>ALTER TABLE "customers" ADD CONSTRAINT "customers_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 183 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 184 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 185 | <code>ALTER TABLE "contracts" ADD CONSTRAINT "contracts_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 186 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 187 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 188 | <code>ALTER TABLE "contracts" ADD CONSTRAINT "contracts_account_id_customer_code_fkey" FOREIGN KEY ("account_id", "customer_code") REFERENCES "customers"("account_id", "customer_code") ON DELETE RESTRICT ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 189 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 190 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 191 | <code>ALTER TABLE "monthly_data_usage" ADD CONSTRAINT "monthly_data_usage_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 192 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 193 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 194 | <code>ALTER TABLE "monthly_data_usage" ADD CONSTRAINT "monthly_data_usage_account_id_msisdn_fkey" FOREIGN KEY ("account_id", "msisdn") REFERENCES "sims"("account_id", "phone_number") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 195 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
