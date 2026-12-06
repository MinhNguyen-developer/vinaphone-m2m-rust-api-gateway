# Chú giải migrations/20261021160000_repair_sync_job_state_columns/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021160000_repair_sync_job_state_columns` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261021160000_repair_sync_job_state_columns/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Repair databases whose recorded sync-state migration predates the current model.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>-- Add missing runtime columns without replacing existing progress or timestamps.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>ALTER TABLE "sync_job_states"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 5 | <code>&nbsp;&nbsp;ADD COLUMN IF NOT EXISTS "state" VARCHAR(20),</code> | Bổ sung cột vào bảng hiện có. |
| 6 | <code>&nbsp;&nbsp;ADD COLUMN IF NOT EXISTS "progress" TEXT,</code> | Bổ sung cột vào bảng hiện có. |
| 7 | <code>&nbsp;&nbsp;ADD COLUMN IF NOT EXISTS "progress_percent" INTEGER,</code> | Bổ sung cột vào bảng hiện có. |
| 8 | <code>&nbsp;&nbsp;ADD COLUMN IF NOT EXISTS "updated_at" TIMESTAMPTZ(3),</code> | Bổ sung cột vào bảng hiện có. |
| 9 | <code>&nbsp;&nbsp;ADD COLUMN IF NOT EXISTS "last_synced_at" TIMESTAMPTZ(3),</code> | Bổ sung cột vào bảng hiện có. |
| 10 | <code>&nbsp;&nbsp;ADD COLUMN IF NOT EXISTS "error" TEXT;</code> | Bổ sung cột vào bảng hiện có. |
| 11 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 12 | <code>UPDATE "sync_job_states"</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 13 | <code>SET "state" = COALESCE(</code> | Chọn giá trị cột hoặc cấu hình phiên theo statement. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"state",</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;CASE</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHEN "error" IS NOT NULL THEN 'failed'</code> | Một điều kiện của CASE và giá trị tương ứng. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHEN "last_synced_at" IS NOT NULL THEN 'completed'</code> | Một điều kiện của CASE và giá trị tương ứng. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ELSE 'idle'</code> | Giá trị dự phòng trong CASE. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;END</code> | Đóng khối hoặc biểu thức CASE đang mở. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"progress" = COALESCE("progress", ''),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"progress_percent" = COALESCE("progress_percent", 0),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"updated_at" = COALESCE("updated_at", CURRENT_TIMESTAMP);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 24 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 25 | <code>ALTER TABLE "sync_job_states"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 26 | <code>&nbsp;&nbsp;ALTER COLUMN "state" SET DEFAULT 'idle',</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 27 | <code>&nbsp;&nbsp;ALTER COLUMN "state" SET NOT NULL,</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 28 | <code>&nbsp;&nbsp;ALTER COLUMN "progress" SET DEFAULT '',</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 29 | <code>&nbsp;&nbsp;ALTER COLUMN "progress" SET NOT NULL,</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 30 | <code>&nbsp;&nbsp;ALTER COLUMN "progress_percent" SET DEFAULT 0,</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 31 | <code>&nbsp;&nbsp;ALTER COLUMN "progress_percent" SET NOT NULL,</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 32 | <code>&nbsp;&nbsp;ALTER COLUMN "updated_at" SET DEFAULT CURRENT_TIMESTAMP,</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 33 | <code>&nbsp;&nbsp;ALTER COLUMN "updated_at" SET NOT NULL;</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
