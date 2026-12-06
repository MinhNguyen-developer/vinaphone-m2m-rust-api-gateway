# Chú giải migrations/20261021140000_expand_sync_job_state_account_scope/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021140000_expand_sync_job_state_account_scope` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261021140000_expand_sync_job_state_account_scope/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Repair databases where the earlier sync-state migration was recorded as applied</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>-- before it included account_id. Keep the legacy job primary key during expansion</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 3 | <code>-- so an older API can continue to upsert by job until the contract phase.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 4 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 5 | <code>ALTER TABLE "sync_job_states"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 6 | <code>&nbsp;&nbsp;ADD COLUMN IF NOT EXISTS "account_id" UUID;</code> | Bổ sung cột vào bảng hiện có. |
| 7 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 8 | <code>UPDATE "sync_job_states"</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 9 | <code>SET "account_id" = '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid</code> | Chọn giá trị cột hoặc cấu hình phiên theo statement. |
| 10 | <code>WHERE "account_id" IS NULL;</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 11 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 12 | <code>ALTER TABLE "sync_job_states"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 13 | <code>&nbsp;&nbsp;ALTER COLUMN "account_id" SET DEFAULT '0f6462cc-2e64-4f50-931b-4e379023ad14'::uuid,</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 14 | <code>&nbsp;&nbsp;ALTER COLUMN "account_id" SET NOT NULL;</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 15 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 16 | <code>CREATE UNIQUE INDEX IF NOT EXISTS "sync_job_states_account_id_job_key"</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 17 | <code>&nbsp;&nbsp;ON "sync_job_states"("account_id", "job");</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 18 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 19 | <code>DO $$</code> | Chạy block PL/pgSQL ẩn danh trong migration. |
| 20 | <code>BEGIN</code> | Bắt đầu khối SQL. Trong DO hoặc function, BEGIN mở khối PL/pgSQL. |
| 21 | <code>&nbsp;&nbsp;IF NOT EXISTS (</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;SELECT 1</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;FROM pg_constraint</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;WHERE conname = 'sync_job_states_account_id_fkey'</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND conrelid = 'sync_job_states'::regclass</code> | Bổ sung điều kiện SQL phải đồng thời đúng. |
| 26 | <code>&nbsp;&nbsp;) THEN</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ALTER TABLE "sync_job_states"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ADD CONSTRAINT "sync_job_states_account_id_fkey"</code> | Đặt ràng buộc để database kiểm cả các tiến trình ghi khác. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FOREIGN KEY ("account_id") REFERENCES "accounts"("id")</code> | Yêu cầu giá trị có bản ghi cha, thường cùng UUID tenant. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON DELETE CASCADE ON UPDATE CASCADE;</code> | Chọn hiệu ứng lên hàng con khi hàng cha bị xóa. |
| 31 | <code>&nbsp;&nbsp;END IF;</code> | Kết thúc nhánh điều kiện của PL/pgSQL. |
| 32 | <code>END $$;</code> | Đóng khối hoặc biểu thức CASE đang mở. |
