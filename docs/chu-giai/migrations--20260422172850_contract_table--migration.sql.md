# Chú giải migrations/20260422172850_contract_table/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260422172850_contract_table` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260422172850_contract_table/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>CREATE TABLE "contracts" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"id" UUID NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"contract_code" VARCHAR(50) NOT NULL,</code> | Cột `contract_code` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"contract_info" TEXT,</code> | Cột `contract_info` dùng kiểu PostgreSQL `TEXT`. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"contract_date" DATE,</code> | Cột `contract_date` dùng kiểu PostgreSQL `DATE`. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"synced_at" TIMESTAMP(3),</code> | Cột `synced_at` dùng kiểu PostgreSQL `TIMESTAMP`. |
| 8 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "contracts_pkey" PRIMARY KEY ("id")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 10 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 11 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 12 | <code>-- CreateTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 13 | <code>CREATE TABLE "_ContractSims" (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"A" UUID NOT NULL,</code> | Cột `A` dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"B" UUID NOT NULL,</code> | Cột `B` dùng kiểu PostgreSQL `UUID` và cấm NULL. |
| 16 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CONSTRAINT "_ContractSims_AB_pkey" PRIMARY KEY ("A","B")</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 18 | <code>);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 19 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 20 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 21 | <code>CREATE UNIQUE INDEX "contracts_contract_code_key" ON "contracts"("contract_code");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 22 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 23 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 24 | <code>CREATE INDEX "_ContractSims_B_index" ON "_ContractSims"("B");</code> | Tạo index hỗ trợ pattern lọc hay sắp xếp trên các cột đã chỉ rõ. |
| 25 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 26 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 27 | <code>ALTER TABLE "_ContractSims" ADD CONSTRAINT "_ContractSims_A_fkey" FOREIGN KEY ("A") REFERENCES "contracts"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 28 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 29 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 30 | <code>ALTER TABLE "_ContractSims" ADD CONSTRAINT "_ContractSims_B_fkey" FOREIGN KEY ("B") REFERENCES "sims"("id") ON DELETE CASCADE ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
