# Chú giải migrations/20260416184439_add_customer_and_contract_info/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416184439_add_customer_and_contract_info` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260416184439_add_customer_and_contract_info/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sims" ADD COLUMN     "contract_info" TEXT,</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>ADD COLUMN     "customer_code" VARCHAR(100),</code> | Bổ sung cột vào bảng hiện có. |
| 4 | <code>ADD COLUMN     "customer_name" VARCHAR(255),</code> | Bổ sung cột vào bảng hiện có. |
| 5 | <code>ADD COLUMN     "province_code" VARCHAR(20);</code> | Bổ sung cột vào bảng hiện có. |
