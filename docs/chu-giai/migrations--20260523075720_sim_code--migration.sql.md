# Chú giải migrations/20260523075720_sim_code/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260523075720_sim_code` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260523075720_sim_code/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- DropForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sims" DROP CONSTRAINT "sims_sim_code_id_fkey";</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 5 | <code>ALTER TABLE "sims" ALTER COLUMN "sim_code_id" SET DATA TYPE VARCHAR(50);</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 6 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 7 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 8 | <code>ALTER TABLE "sims" ADD CONSTRAINT "sims_sim_code_id_fkey" FOREIGN KEY ("sim_code_id") REFERENCES "sim_codes"("code") ON DELETE SET NULL ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
