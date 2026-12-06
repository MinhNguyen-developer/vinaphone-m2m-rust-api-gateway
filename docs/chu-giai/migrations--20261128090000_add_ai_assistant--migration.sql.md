# Chú giải migrations/20261128090000_add_ai_assistant/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261128090000_add_ai_assistant` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20261128090000_add_ai_assistant/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Additive: no business rows or Vinaphone source fields are changed.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>CREATE TABLE "ai_conversations" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 3 | <code>&nbsp;&nbsp;"id" UUID NOT NULL, "account_id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 4 | <code>&nbsp;&nbsp;"title" VARCHAR(100) NOT NULL DEFAULT 'Hội thoại mới',</code> | Cột `title` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 5 | <code>&nbsp;&nbsp;"active_turn_id" UUID, "lease_expires_at" TIMESTAMPTZ(3),</code> | Cột `active_turn_id` dùng kiểu PostgreSQL `UUID`. |
| 6 | <code>&nbsp;&nbsp;"created_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `created_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 7 | <code>&nbsp;&nbsp;"updated_at" TIMESTAMPTZ(3) NOT NULL,</code> | Cột `updated_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL. |
| 8 | <code>&nbsp;&nbsp;CONSTRAINT "ai_conversations_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 9 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 10 | <code>CREATE UNIQUE INDEX "ai_conversations_account_id_id_key" ON "ai_conversations"("account_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 11 | <code>CREATE INDEX "ai_conversations_account_id_updated_at_idx" ON "ai_conversations"("account_id", "updated_at");</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 12 | <code>CREATE TABLE "ai_messages" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 13 | <code>&nbsp;&nbsp;"id" UUID NOT NULL, "account_id" UUID NOT NULL, "conversation_id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 14 | <code>&nbsp;&nbsp;"request_id" UUID NOT NULL, "role" VARCHAR(20) NOT NULL,</code> | Cột `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 15 | <code>&nbsp;&nbsp;"status" VARCHAR(20) NOT NULL DEFAULT 'completed', "content" TEXT NOT NULL,</code> | Cột `status` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 16 | <code>&nbsp;&nbsp;"payload" JSONB, "created_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) dùng kiểu PostgreSQL `JSONB` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 17 | <code>&nbsp;&nbsp;CONSTRAINT "ai_messages_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 18 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 19 | <code>CREATE UNIQUE INDEX "ai_messages_account_id_conversation_id_request_id_role_key" ON "ai_messages"("account_id", "conversation_id", "request_id", "role");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 20 | <code>CREATE UNIQUE INDEX "ai_messages_account_id_conversation_id_id_key" ON "ai_messages"("account_id", "conversation_id", "id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 21 | <code>CREATE INDEX "ai_messages_account_id_conversation_id_created_at_id_idx" ON "ai_messages"("account_id", "conversation_id", "created_at", "id");</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 22 | <code>CREATE TABLE "ai_actions" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 23 | <code>&nbsp;&nbsp;"id" UUID NOT NULL, "account_id" UUID NOT NULL, "conversation_id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 24 | <code>&nbsp;&nbsp;"source_message_id" UUID NOT NULL, "operation" VARCHAR(50) NOT NULL,</code> | Cột `source_message_id` dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 25 | <code>&nbsp;&nbsp;"status" VARCHAR(20) NOT NULL DEFAULT 'pending', "command" JSONB NOT NULL,</code> | Cột `status` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 26 | <code>&nbsp;&nbsp;"preview" JSONB NOT NULL, "snapshot" VARCHAR(64) NOT NULL, "result" JSONB,</code> | Cột `preview` dùng kiểu PostgreSQL `JSONB` và cấm NULL. |
| 27 | <code>&nbsp;&nbsp;"expires_at" TIMESTAMPTZ(3) NOT NULL,</code> | Cột `expires_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL. |
| 28 | <code>&nbsp;&nbsp;"created_at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,</code> | Cột `created_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 29 | <code>&nbsp;&nbsp;"updated_at" TIMESTAMPTZ(3) NOT NULL,</code> | Cột `updated_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL. |
| 30 | <code>&nbsp;&nbsp;CONSTRAINT "ai_actions_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 31 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 32 | <code>CREATE UNIQUE INDEX "ai_actions_account_id_source_message_id_key" ON "ai_actions"("account_id", "source_message_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 33 | <code>CREATE INDEX "ai_actions_account_id_conversation_id_created_at_idx" ON "ai_actions"("account_id", "conversation_id", "created_at");</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 34 | <code>ALTER TABLE "ai_conversations" ADD CONSTRAINT "ai_conversations_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 35 | <code>ALTER TABLE "ai_messages" ADD CONSTRAINT "ai_messages_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 36 | <code>ALTER TABLE "ai_messages" ADD CONSTRAINT "ai_messages_account_id_conversation_id_fkey" FOREIGN KEY ("account_id", "conversation_id") REFERENCES "ai_conversations"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 37 | <code>ALTER TABLE "ai_actions" ADD CONSTRAINT "ai_actions_account_id_fkey" FOREIGN KEY ("account_id") REFERENCES "accounts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 38 | <code>ALTER TABLE "ai_actions" ADD CONSTRAINT "ai_actions_account_id_conversation_id_fkey" FOREIGN KEY ("account_id", "conversation_id") REFERENCES "ai_conversations"("account_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 39 | <code>ALTER TABLE "ai_actions" ADD CONSTRAINT "ai_actions_account_id_conversation_id_source_message_id_fkey" FOREIGN KEY ("account_id", "conversation_id", "source_message_id") REFERENCES "ai_messages"("account_id", "conversation_id", "id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
