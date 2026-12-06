# Chú giải migrations/20260523082649_add_simcode_description_createdat/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260523082649_add_simcode_description_createdat` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260523082649_add_simcode_description_createdat/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sim_codes" ADD COLUMN     "created_at" TIMESTAMP(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>ADD COLUMN     "description" TEXT;</code> | Bổ sung cột vào bảng hiện có. |
