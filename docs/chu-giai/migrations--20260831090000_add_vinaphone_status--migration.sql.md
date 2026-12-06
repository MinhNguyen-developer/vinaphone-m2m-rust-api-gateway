# Chú giải migrations/20260831090000_add_vinaphone_status/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260831090000_add_vinaphone_status` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260831090000_add_vinaphone_status/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>ALTER TABLE "sims" ADD COLUMN "vinaphone_status" INTEGER;</code> | Đổi cấu trúc của bảng đã tồn tại. |
