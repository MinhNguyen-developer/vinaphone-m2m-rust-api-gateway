# Chú giải migrations/20261128100000_ai_assistant_phase2/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261128100000_ai_assistant_phase2` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261128100000_ai_assistant_phase2/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Expand only: preserve business data and historical AI conversations.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "ai_conversations" ADD COLUMN "archived_at" TIMESTAMPTZ(3),</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 3 | <code>ADD COLUMN "last_activity_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP;</code> | Bổ sung cột vào bảng hiện có. |
| 4 | <code>UPDATE "ai_conversations" c SET "last_activity_at" = GREATEST(c."updated_at", c."created_at",</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 5 | <code>&nbsp;&nbsp;(SELECT MAX(m."created_at") FROM "ai_messages" m WHERE m."account_id" = c."account_id" AND m."conversation_id" = c."id"),</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 6 | <code>&nbsp;&nbsp;(SELECT MAX(a."updated_at") FROM "ai_actions" a WHERE a."account_id" = c."account_id" AND a."conversation_id" = c."id"));</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 7 | <code>CREATE INDEX "ai_conversations_retention_idx" ON "ai_conversations" ("account_id", "archived_at", "last_activity_at", "id");</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 8 | <code>CREATE TABLE "ai_imports" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 9 | <code>&nbsp;&nbsp;"id" UUID NOT NULL, "account_id" UUID NOT NULL, "conversation_id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 10 | <code>&nbsp;&nbsp;"request_id" UUID NOT NULL, "filename" VARCHAR(255) NOT NULL, "sheet" VARCHAR(100) NOT NULL,</code> | Cột `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 11 | <code>&nbsp;&nbsp;"mapping" JSONB NOT NULL, "rows" JSONB NOT NULL, "row_count" INTEGER NOT NULL,</code> | Cột `mapping` dùng kiểu PostgreSQL `JSONB` và cấm NULL. |
| 12 | <code>&nbsp;&nbsp;"sim_count" INTEGER NOT NULL, "payload_hash" VARCHAR(64) NOT NULL,</code> | Cột `sim_count` dùng kiểu PostgreSQL `INTEGER` và cấm NULL. |
| 13 | <code>&nbsp;&nbsp;"created_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `created_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 14 | <code>&nbsp;&nbsp;CONSTRAINT "ai_imports_pkey" PRIMARY KEY ("id"),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 15 | <code>&nbsp;&nbsp;CONSTRAINT "ai_imports_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 16 | <code>&nbsp;&nbsp;CONSTRAINT "ai_imports_account_id_conversation_id_fkey" FOREIGN KEY ("account_id", "conversation_id") REFERENCES "ai_conversations"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 17 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 18 | <code>CREATE UNIQUE INDEX "ai_imports_request_key" ON "ai_imports"("account_id", "conversation_id", "request_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 19 | <code>CREATE INDEX "ai_imports_conversation_idx" ON "ai_imports"("account_id", "conversation_id", "created_at", "id");</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
