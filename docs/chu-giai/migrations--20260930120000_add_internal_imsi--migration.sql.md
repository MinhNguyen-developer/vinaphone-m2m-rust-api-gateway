# Chú giải migrations/20260930120000_add_internal_imsi/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260930120000_add_internal_imsi` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260930120000_add_internal_imsi/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>ALTER TABLE "sims"</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 2 | <code>ADD COLUMN "internal_imsi" VARCHAR(10);</code> | Bổ sung cột vào bảng hiện có. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>UPDATE "sims"</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 5 | <code>SET "internal_imsi" = RIGHT("imsi", 10);</code> | Chọn giá trị cột hoặc cấu hình phiên theo statement. |
| 6 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 7 | <code>CREATE OR REPLACE FUNCTION sync_internal_imsi_from_imsi()</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 8 | <code>RETURNS TRIGGER AS $$</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 9 | <code>BEGIN</code> | Bắt đầu khối SQL. Trong DO hoặc function, BEGIN mở khối PL/pgSQL. |
| 10 | <code>&nbsp;&nbsp;NEW."internal_imsi" := RIGHT(NEW."imsi", 10);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 11 | <code>&nbsp;&nbsp;RETURN NEW;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 12 | <code>END;</code> | Đóng khối hoặc biểu thức CASE đang mở. |
| 13 | <code>$$ LANGUAGE plpgsql;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 14 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 15 | <code>CREATE TRIGGER "sims_sync_internal_imsi"</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 16 | <code>BEFORE INSERT OR UPDATE ON "sims"</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 17 | <code>FOR EACH ROW</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 18 | <code>EXECUTE FUNCTION sync_internal_imsi_from_imsi();</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
