# Chú giải migrations/20260426165535_status_to_int/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260426165535_status_to_int` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260426165535_status_to_int/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Migrate status column from VARCHAR to INT without data loss</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>-- 1 = Mới, 2 = Đã hoạt động, 3 = Đã xác nhận</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>ALTER TABLE "sims" ADD COLUMN "status_new" INTEGER NOT NULL DEFAULT 1;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 5 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 6 | <code>UPDATE "sims" SET "status_new" = CASE</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 7 | <code>&nbsp;&nbsp;WHEN status = 'Đã hoạt động' THEN 2</code> | Một điều kiện của CASE và giá trị tương ứng. |
| 8 | <code>&nbsp;&nbsp;WHEN status = 'Đã xác nhận'  THEN 3</code> | Một điều kiện của CASE và giá trị tương ứng. |
| 9 | <code>&nbsp;&nbsp;ELSE 1</code> | Giá trị dự phòng trong CASE. |
| 10 | <code>END;</code> | Đóng khối hoặc biểu thức CASE đang mở. |
| 11 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 12 | <code>ALTER TABLE "sims" DROP COLUMN "status";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 13 | <code>ALTER TABLE "sims" RENAME COLUMN "status_new" TO "status";</code> | Đổi cấu trúc của bảng đã tồn tại. |
