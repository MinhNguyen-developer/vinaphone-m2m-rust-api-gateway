# Chú giải migrations/20261130150000_repair_sync_job_state_nullable_timestamp/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261130150000_repair_sync_job_state_nullable_timestamp` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261130150000_repair_sync_job_state_nullable_timestamp/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Older databases retained NOT NULL when the sync state table only stored</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>-- successful completions. A new/running/failed job may have no successful sync.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 3 | <code>-- Align that legacy constraint with the existing optional Prisma field without</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 4 | <code>-- inventing completion times or changing any stored timestamps.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 5 | <code>BEGIN;</code> | Bắt đầu khối SQL. Trong DO hoặc function, BEGIN mở khối PL/pgSQL. |
| 6 | <code>SET LOCAL lock_timeout = '5s';</code> | Đặt cấu hình có hiệu lực trong transaction hiện tại. |
| 7 | <code>ALTER TABLE "sync_job_states"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 8 | <code>&nbsp;&nbsp;ALTER COLUMN "last_synced_at" DROP NOT NULL;</code> | Đổi kiểu, mặc định hoặc ràng buộc của cột hiện có. |
| 9 | <code>COMMIT;</code> | Chốt transaction để ghi toàn bộ thay đổi xuống PostgreSQL. |
