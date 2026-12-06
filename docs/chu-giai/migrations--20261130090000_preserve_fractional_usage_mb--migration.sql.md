# Chú giải migrations/20261130090000_preserve_fractional_usage_mb/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261130090000_preserve_fractional_usage_mb` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261130090000_preserve_fractional_usage_mb/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Widen integer MB counters without rescaling existing values.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>-- Keep JSON numeric values compatible with existing API/dashboard consumers.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 3 | <code>BEGIN;</code> | Bắt đầu khối SQL. Trong DO hoặc function, BEGIN mở khối PL/pgSQL. |
| 4 | <code>SET LOCAL lock_timeout = '5s';</code> | Đặt cấu hình có hiệu lực trong transaction hiện tại. |
| 5 | <code>SET LOCAL statement_timeout = '30s';</code> | Đặt cấu hình có hiệu lực trong transaction hiện tại. |
| 6 | <code>ALTER TABLE "sims" ALTER COLUMN "used_mb" TYPE DOUBLE PRECISION USING "used_mb"::DOUBLE PRECISION;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 7 | <code>ALTER TABLE "usage_history" ALTER COLUMN "used_mb" TYPE DOUBLE PRECISION USING "used_mb"::DOUBLE PRECISION;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 8 | <code>ALTER TABLE "master_sims" ALTER COLUMN "used_mb" TYPE DOUBLE PRECISION USING "used_mb"::DOUBLE PRECISION;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 9 | <code>ALTER TABLE "monthly_data_usage" ALTER COLUMN "data_used_mb" TYPE DOUBLE PRECISION USING "data_used_mb"::DOUBLE PRECISION;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 10 | <code>COMMIT;</code> | Chốt transaction để ghi toàn bộ thay đổi xuống PostgreSQL. |
