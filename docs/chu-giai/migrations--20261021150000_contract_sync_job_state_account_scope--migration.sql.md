# Chú giải migrations/20261021150000_contract_sync_job_state_account_scope/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021150000_contract_sync_job_state_account_scope` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261021150000_contract_sync_job_state_account_scope/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Run after the tenant-aware API is live and all older API instances are stopped.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>-- The expand phase already added a composite unique index, so the new API can use</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 3 | <code>-- (account_id, job) before this migration promotes it to the primary key.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 4 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 5 | <code>DO $$</code> | Chạy block PL/pgSQL ẩn danh trong migration. |
| 6 | <code>DECLARE</code> | Khai báo biến trong khối PL/pgSQL. |
| 7 | <code>&nbsp;&nbsp;existing_primary_key TEXT;</code> | Cột `existing_primary_key` dùng kiểu PostgreSQL `TEXT`. |
| 8 | <code>BEGIN</code> | Bắt đầu khối SQL. Trong DO hoặc function, BEGIN mở khối PL/pgSQL. |
| 9 | <code>&nbsp;&nbsp;SELECT conname</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;INTO existing_primary_key</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 11 | <code>&nbsp;&nbsp;FROM pg_constraint</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 12 | <code>&nbsp;&nbsp;WHERE conrelid = 'sync_job_states'::regclass</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AND contype = 'p';</code> | Bổ sung điều kiện SQL phải đồng thời đúng. |
| 14 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 15 | <code>&nbsp;&nbsp;IF existing_primary_key IS NOT NULL THEN</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;EXECUTE format(</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'ALTER TABLE "sync_job_states" DROP CONSTRAINT %I',</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;existing_primary_key</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 20 | <code>&nbsp;&nbsp;END IF;</code> | Kết thúc nhánh điều kiện của PL/pgSQL. |
| 21 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 22 | <code>&nbsp;&nbsp;ALTER TABLE "sync_job_states"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ADD CONSTRAINT "sync_job_states_pkey"</code> | Đặt ràng buộc để database kiểm cả các tiến trình ghi khác. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;PRIMARY KEY USING INDEX "sync_job_states_account_id_job_key";</code> | Chỉ định khóa chính để định danh một hàng. |
| 25 | <code>END $$;</code> | Đóng khối hoặc biểu thức CASE đang mở. |
