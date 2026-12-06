# Chú giải migrations/20261020120000_add_sync_job_state/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261020120000_add_sync_job_state` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261020120000_add_sync_job_state/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>CREATE TABLE "sync_job_states" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"account_id" UUID NOT NULL DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid,</code> | Cột `account_id` (UUID tenant, giới hạn dữ liệu thuộc tài khoản này) dùng kiểu PostgreSQL `UUID` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"job" VARCHAR(50) NOT NULL,</code> | Cột `job` (nhóm việc trong một lượt đồng bộ) dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"state" VARCHAR(20) NOT NULL DEFAULT 'idle',</code> | Cột `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) dùng kiểu PostgreSQL `VARCHAR` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"progress" TEXT NOT NULL DEFAULT '',</code> | Cột `progress` dùng kiểu PostgreSQL `TEXT` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"progress_percent" INTEGER NOT NULL DEFAULT 0,</code> | Cột `progress_percent` dùng kiểu PostgreSQL `INTEGER` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"updated_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `updated_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"last_synced_at" TIMESTAMPTZ(3),</code> | Cột `last_synced_at` dùng kiểu PostgreSQL `TIMESTAMPTZ`. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"error" TEXT,</code> | Cột `error` (lỗi cần chuyển thành mã hoặc ghi log) dùng kiểu PostgreSQL `TEXT`. |
| 10 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "sync_job_states_pkey" PRIMARY KEY ("account_id", "job"),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "sync_job_states_account_id_fkey" FOREIGN KEY ("account_id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE</code> | Chỉ rõ bảng và cột mà foreign key phải tham chiếu. |
| 14 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
