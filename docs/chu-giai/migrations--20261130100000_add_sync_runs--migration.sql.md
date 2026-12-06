# Chú giải migrations/20261130100000_add_sync_runs/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261130100000_add_sync_runs` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261130100000_add_sync_runs/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>CREATE TABLE "sync_runs" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"account_id" UUID NOT NULL,</code> | Cột `account_id` (UUID tenant, giới hạn dữ liệu thuộc tài khoản này) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"source" VARCHAR(12) NOT NULL,</code> | Cột `source` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"status" VARCHAR(20) NOT NULL,</code> | Cột `status` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"jobs" JSONB NOT NULL,</code> | Cột `jobs` dùng kiểu PostgreSQL `JSONB` và cấm NULL. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"scope" JSONB NOT NULL,</code> | Cột `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) dùng kiểu PostgreSQL `JSONB` và cấm NULL. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"month" CHAR(7) NOT NULL,</code> | Cột `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) dùng kiểu PostgreSQL `CHAR` và cấm NULL. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"details" JSONB NOT NULL,</code> | Cột `details` dùng kiểu PostgreSQL `JSONB` và cấm NULL. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"revision" INTEGER NOT NULL DEFAULT 0,</code> | Cột `revision` dùng kiểu PostgreSQL `INTEGER` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"retry_of_run_id" UUID,</code> | Cột `retry_of_run_id` dùng kiểu PostgreSQL `UUID`. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"created_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `created_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"started_at" TIMESTAMPTZ(3),</code> | Cột `started_at` dùng kiểu PostgreSQL `TIMESTAMPTZ`. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"finished_at" TIMESTAMPTZ(3),</code> | Cột `finished_at` dùng kiểu PostgreSQL `TIMESTAMPTZ`. |
| 16 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "sync_runs_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 18 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 19 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 20 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 21 | <code>CREATE TABLE "sync_run_issues" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"account_id" UUID NOT NULL,</code> | Cột `account_id` (UUID tenant, giới hạn dữ liệu thuộc tài khoản này) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"run_id" UUID NOT NULL,</code> | Cột `run_id` (UUID của lượt sync) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"step_id" VARCHAR(30) NOT NULL,</code> | Cột `step_id` (tên định danh bước để ghi trạng thái và lỗi) dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"operation" VARCHAR(120) NOT NULL,</code> | Cột `operation` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"target_key" VARCHAR(256) NOT NULL,</code> | Cột `target_key` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"target" JSONB NOT NULL,</code> | Cột `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) dùng kiểu PostgreSQL `JSONB` và cấm NULL. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"code" VARCHAR(64) NOT NULL,</code> | Cột `code` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"message" TEXT NOT NULL,</code> | Cột `message` dùng kiểu PostgreSQL `TEXT` và cấm NULL. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"http_status" INTEGER,</code> | Cột `http_status` dùng kiểu PostgreSQL `INTEGER`. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"attempt" INTEGER NOT NULL DEFAULT 1,</code> | Cột `attempt` dùng kiểu PostgreSQL `INTEGER` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"max_attempts" INTEGER NOT NULL DEFAULT 3,</code> | Cột `max_attempts` dùng kiểu PostgreSQL `INTEGER` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"status" VARCHAR(20) NOT NULL,</code> | Cột `status` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"retryable" BOOLEAN NOT NULL DEFAULT false,</code> | Cột `retryable` dùng kiểu PostgreSQL `BOOLEAN` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"retry_at" TIMESTAMPTZ(3),</code> | Cột `retry_at` dùng kiểu PostgreSQL `TIMESTAMPTZ`. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"first_occurred_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `first_occurred_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"last_occurred_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `last_occurred_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"resolved_at" TIMESTAMPTZ(3),</code> | Cột `resolved_at` dùng kiểu PostgreSQL `TIMESTAMPTZ`. |
| 40 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "sync_run_issues_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 42 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 43 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 44 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 45 | <code>CREATE INDEX "sync_runs_account_id_created_at_id_idx" ON "sync_runs"("account_id", "created_at" DESC, "id" DESC);</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 46 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 47 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 48 | <code>CREATE INDEX "sync_runs_account_id_status_created_at_idx" ON "sync_runs"("account_id", "status", "created_at" DESC);</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 49 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 50 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 51 | <code>CREATE UNIQUE INDEX "sync_runs_account_id_id_key" ON "sync_runs"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 52 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 53 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 54 | <code>CREATE INDEX "sync_run_issues_account_id_run_id_step_id_status_idx" ON "sync_run_issues"("account_id", "run_id", "step_id", "status");</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 55 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 56 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 57 | <code>CREATE INDEX "sync_run_issues_account_id_retry_at_idx" ON "sync_run_issues"("account_id", "retry_at");</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 58 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 59 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 60 | <code>CREATE UNIQUE INDEX "sync_run_issues_account_id_run_id_step_id_operation_target__key" ON "sync_run_issues"("account_id", "run_id", "step_id", "operation", "target_key");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 61 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 62 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 63 | <code>ALTER TABLE "sync_runs" ADD CONSTRAINT "sync_runs_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 64 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 65 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 66 | <code>ALTER TABLE "sync_runs" ADD CONSTRAINT "sync_runs_account_id_retry_of_run_id_fkey" FOREIGN KEY ("account_id", "retry_of_run_id") REFERENCES "sync_runs"("account_id", "id") ON DELETE NO ACTION ON UPDATE NO ACTION;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 67 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 68 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 69 | <code>ALTER TABLE "sync_run_issues" ADD CONSTRAINT "sync_run_issues_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 70 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 71 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 72 | <code>ALTER TABLE "sync_run_issues" ADD CONSTRAINT "sync_run_issues_account_id_run_id_fkey" FOREIGN KEY ("account_id", "run_id") REFERENCES "sync_runs"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 73 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
