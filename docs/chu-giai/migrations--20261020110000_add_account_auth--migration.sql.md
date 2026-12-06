# Chú giải migrations/20261020110000_add_account_auth/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261020110000_add_account_auth` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261020110000_add_account_auth/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>CREATE TABLE "accounts" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"email" VARCHAR(255),</code> | Cột `email` (địa chỉ tài khoản dùng tại bước xác thực) dùng kiểu PostgreSQL `VARCHAR`. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"password_hash" TEXT,</code> | Cột `password_hash` (hash scrypt có salt của mật khẩu) dùng kiểu PostgreSQL `TEXT`. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"vinaphone_token_ciphertext" TEXT,</code> | Cột `vinaphone_token_ciphertext` dùng kiểu PostgreSQL `TEXT`. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"vinaphone_token_iv" VARCHAR(64),</code> | Cột `vinaphone_token_iv` dùng kiểu PostgreSQL `VARCHAR`. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"vinaphone_token_tag" VARCHAR(64),</code> | Cột `vinaphone_token_tag` dùng kiểu PostgreSQL `VARCHAR`. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"token_expires_at" TIMESTAMPTZ(3),</code> | Cột `token_expires_at` dùng kiểu PostgreSQL `TIMESTAMPTZ`. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"created_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `created_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"updated_at" TIMESTAMPTZ(3) NOT NULL,</code> | Cột `updated_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL. |
| 11 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "accounts_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 13 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 14 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 15 | <code>CREATE UNIQUE INDEX "accounts_email_key" ON "accounts"("email");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 16 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 17 | <code>-- Reserve a stable UUID for the existing Vinaphone account's data. Its email and</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 18 | <code>-- credentials are bound only after that account successfully authenticates.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 19 | <code>INSERT INTO "accounts" ("id", "created_at", "updated_at")</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 20 | <code>VALUES (</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;'0f6462cc-2e64-4f50-931b-4e379023ad14',</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CURRENT_TIMESTAMP,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CURRENT_TIMESTAMP</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 24 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
